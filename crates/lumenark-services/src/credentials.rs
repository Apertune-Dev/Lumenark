//! Content Credentials (C2PA) of a photo, read and checked offline (ADR-065).
//!
//! Everything in a file comes from somebody else. Texts are cut to a limited
//! length and shown as plain text, links are never opened, and checking never
//! connects anywhere: the `c2pa` crate is compiled without its HTTP features,
//! remote manifests are not fetched, and revocation is not asked, because that
//! would tell a certificate's issuer which photos somebody looks at. Nothing is
//! stored in the catalog; credentials are read from the file when they are
//! shown, in the background, so imports stay as fast as they are.
//!
//! The app never says that content is "real" or "authentic". A signature says
//! who signed, not that the content is true.

use std::path::Path;

use c2pa::assertions::Actions;
use c2pa::{Context, DigitalSourceType, Error, Reader, Settings, ValidationState};

mod update;

pub use update::{
    ContentCredentialsSettings, TRUST_LIST_BASE_URL, TrustListUpdate, TrustListUpdateError,
    remove_stored_trust_lists, trust_lists, update_trust_lists,
};

/// The trust list of signers, built into the app (CC BY 4.0, see
/// `assets/c2pa/README.md`). Users can turn on updates in the settings.
const TRUST_LIST_PEM: &str = include_str!("../../../assets/c2pa/C2PA-TRUST-LIST.pem");
/// The trust list of time-stamp authorities, built into the app.
const TSA_TRUST_LIST_PEM: &str = include_str!("../../../assets/c2pa/C2PA-TSA-TRUST-LIST.pem");

/// Issue date of the bundled trust lists, shown with the details of the
/// credentials. Update it together with the lists (`assets/c2pa/update.sh`).
pub const BUNDLED_TRUST_LIST_DATE: &str = "2026-12-21";

/// Longest text taken from a file. Everything in a file is untrusted input.
const MAX_TEXT_LEN: usize = 256;

/// Largest decompressed manifest store that is read, in megabytes. Larger
/// ones count as unreadable. `c2pa` applies this limit when it decompresses
/// a brotli-compressed manifest store, against decompression bombs; an
/// uncompressed store is bounded only by the size of the file.
const MAX_MANIFEST_MB: usize = 8;

/// The trust lists that credentials are checked against.
#[derive(Clone, Debug)]
pub struct TrustLists {
    /// PEM bundle of the trusted signers.
    pub signers_pem: String,
    /// PEM bundle of the trusted time-stamp authorities.
    pub time_stamps_pem: String,
    /// Issue date of the lists, shown with the details of the credentials.
    pub issue_date: String,
}

/// The trust lists that come with the app.
pub fn bundled_trust_lists() -> TrustLists {
    TrustLists {
        signers_pem: TRUST_LIST_PEM.to_string(),
        time_stamps_pem: TSA_TRUST_LIST_PEM.to_string(),
        issue_date: BUNDLED_TRUST_LIST_DATE.to_string(),
    }
}

/// What the app knows about the Content Credentials of a photo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CredentialsState {
    /// The photo has no credentials, or its format cannot contain them. That
    /// is normal and not a warning.
    None,
    /// Credentials are present but cannot be read, for example because they
    /// are damaged or too large. The photo stays usable.
    Unreadable,
    /// The photo names an address on the internet where its credentials are
    /// stored. The app does not connect to it (ADR-065).
    StoredElsewhere,
    /// Credentials were read from the photo.
    Present(Credentials),
}

/// Credentials that were read from a photo. All texts come from the file and
/// are untrusted input: they are cut to a limited length and shown as plain
/// text, and links in them are never opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Credentials {
    /// Whether the signature fits the file, and whether the signer is trusted.
    pub signature: SignatureState,
    /// Name the signer gave (the common name of its certificate), if any.
    pub signer: Option<String>,
    /// Issuer of the signer's certificate, if any.
    pub signer_issuer: Option<String>,
    /// Time the signature was made, as the file states it.
    pub signing_time: Option<String>,
    /// Device or program that made the credentials, if named.
    pub generator: Option<String>,
    /// Kinds of edits the credentials list, as their labels in the standard.
    pub actions: Vec<String>,
    /// Whether the credentials say that AI was used.
    pub ai_used: bool,
    /// Earlier versions named in the credentials, each with its own state.
    pub ingredients: Vec<IngredientCredentials>,
    /// Issue date of the trust list that was used.
    pub trust_list_date: String,
}

/// Whether the signature of a photo fits the file, and whether the signer is
/// on the trust list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignatureState {
    /// The signature fits the file, and the signer is on the trust list.
    Trusted,
    /// The signature fits the file, but the signer is not on the trust list.
    UnknownSigner,
    /// The photo or its credentials were changed after they were signed.
    ChangedAfterSigning,
}

/// An earlier version named in the credentials of a photo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IngredientCredentials {
    /// Title the earlier version gave itself, if any.
    pub title: Option<String>,
    /// Whether the signature of the earlier version still fits.
    pub state: IngredientState,
}

/// Whether the signature of an earlier version still fits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IngredientState {
    /// The signature of this earlier version fits.
    Valid,
    /// This earlier version was changed after it was signed.
    ChangedAfterSigning,
    /// The state of this earlier version could not be checked.
    Unknown,
}

/// Whether a photo has Content Credentials at all, without checking them.
///
/// This is cheap enough to run for every photo before an export: the
/// manifest is read, but its signature is not verified, so the file is not
/// hashed. Formats that cannot contain readable credentials count as none.
/// A file that can be opened but not parsed counts as having credentials,
/// so that the warning before an export errs toward saying too much rather
/// than losing credentials silently; a file that cannot be opened counts as
/// none.
pub fn has_credentials(path: &Path) -> bool {
    let Some(format) = c2pa::format_from_path(path) else {
        return false;
    };
    if !Reader::supported_mime_types()
        .iter()
        .any(|mime| mime == &format)
    {
        return false;
    }
    let Ok(settings) = Settings::new().with_value("verify.verify_after_reading", false) else {
        return true;
    };
    let Ok(context) = Context::new().with_settings(settings) else {
        return true;
    };
    let Ok(file) = std::fs::File::open(path) else {
        return false;
    };
    match Reader::from_context(context).with_stream(&format, file) {
        Ok(reader) => reader.active_manifest().is_some() || reader.remote_url().is_some(),
        // No manifest in the file: the photo simply has no credentials.
        Err(Error::JumbfNotFound) => false,
        // Uncertain: warn rather than lose credentials silently.
        Err(_) => true,
    }
}

/// Reads the Content Credentials of the photo at `path` against the given
/// trust lists.
///
/// This is meant to run in the background when the information of a photo is
/// shown, not during an import. It never connects anywhere and never changes
/// the photo.
pub fn read_credentials(path: &Path, trust: &TrustLists) -> CredentialsState {
    // Formats that cannot contain credentials show nothing.
    let Some(format) = c2pa::format_from_path(path) else {
        return CredentialsState::None;
    };
    if !Reader::supported_mime_types()
        .iter()
        .any(|mime| mime == &format)
    {
        return CredentialsState::None;
    }
    let Ok(context) = context(trust) else {
        // The bundled lists are reviewed before a release; if they cannot be
        // loaded, no credentials can be checked.
        tracing::error!("cannot load the C2PA trust lists; credentials cannot be checked");
        return CredentialsState::Unreadable;
    };
    let Ok(file) = std::fs::File::open(path) else {
        return CredentialsState::None;
    };
    let reader = match Reader::from_context(context).with_stream(&format, file) {
        Ok(reader) => reader,
        // No manifest in the file: the photo simply has no credentials.
        Err(Error::JumbfNotFound) => return CredentialsState::None,
        Err(error) => {
            tracing::debug!(%error, "credentials of a photo cannot be read");
            return CredentialsState::Unreadable;
        }
    };
    // A photo can name an address where its credentials are stored. The app
    // never connects to it (ADR-065).
    if !reader.is_embedded() && reader.remote_url().is_some() {
        return CredentialsState::StoredElsewhere;
    }
    let Some(manifest) = reader.active_manifest() else {
        return CredentialsState::None;
    };
    let signature = match reader.validation_state() {
        ValidationState::Trusted => SignatureState::Trusted,
        ValidationState::Valid => SignatureState::UnknownSigner,
        ValidationState::Invalid => SignatureState::ChangedAfterSigning,
    };
    let (actions, ai_used) = read_actions(manifest);
    let ingredients = manifest
        .ingredients()
        .iter()
        .map(|ingredient| {
            let state = match ingredient.validation_results() {
                Some(results) => match results.validation_state() {
                    ValidationState::Invalid => IngredientState::ChangedAfterSigning,
                    ValidationState::Valid | ValidationState::Trusted => IngredientState::Valid,
                },
                None => IngredientState::Unknown,
            };
            IngredientCredentials {
                title: ingredient.title().map(cut_text),
                state,
            }
        })
        .collect();
    CredentialsState::Present(Credentials {
        signature,
        signer: manifest.common_name().map(|name| cut_text(&name)),
        signer_issuer: manifest.issuer().map(|issuer| cut_text(&issuer)),
        signing_time: manifest.time().map(|time| cut_text(&time)),
        generator: manifest
            .claim_generator_info
            .as_ref()
            .and_then(|infos| infos.first())
            .map(|info| cut_text(&info.name))
            .or_else(|| manifest.claim_generator().map(cut_text)),
        actions,
        ai_used,
        ingredients,
        trust_list_date: trust.issue_date.clone(),
    })
}

/// Builds the context that reads and checks credentials, with the given trust
/// lists and limits for the size that is read.
fn context(trust: &TrustLists) -> c2pa::Result<Context> {
    let anchors = serde_json::json!([
        { "trust_anchors": trust.signers_pem, "trust_kind": "manifest" },
        { "trust_anchors": trust.time_stamps_pem, "trust_kind": "tsa" },
    ]);
    let settings = Settings::new()
        .with_value("trust.anchors", anchors)?
        .with_value("core.max_decompressed_manifest_size_in_mb", MAX_MANIFEST_MB)?;
    Context::new().with_settings(settings)
}

/// The kinds of edits in the credentials, and whether they say AI was used.
/// A manifest can carry several actions assertions (a created list and one or
/// more gathered lists), so all of them are read.
fn read_actions(manifest: &c2pa::Manifest) -> (Vec<String>, bool) {
    let mut labels = Vec::new();
    let mut ai_used = false;
    for assertion in manifest.assertions() {
        if !assertion.label().starts_with(Actions::LABEL) {
            continue;
        }
        let Ok(actions) = assertion.to_assertion::<Actions>() else {
            continue;
        };
        for action in &actions.actions {
            labels.push(cut_text(action.action()));
            if let Some(source) = action.source_type() {
                ai_used |= matches!(
                    source,
                    DigitalSourceType::TrainedAlgorithmicMedia
                        | DigitalSourceType::TrainedAlgorithmicData
                        | DigitalSourceType::AlgorithmicMedia
                        | DigitalSourceType::AlgorithmicallyEnhanced
                        | DigitalSourceType::CompositeWithTrainedAlgorithmicMedia
                        | DigitalSourceType::CompositeSynthetic
                        | DigitalSourceType::DataDrivenMedia
                );
            }
        }
    }
    (labels, ai_used)
}

/// Cuts a text from a file to a limited length. Everything in a file is
/// untrusted input.
fn cut_text(text: &str) -> String {
    text.chars().take(MAX_TEXT_LEN).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::Cursor;
    use std::path::PathBuf;

    use c2pa::assertions::Action;
    use c2pa::{Builder, ClaimGeneratorInfo, SigningAlg};
    use rcgen::{
        BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer,
        KeyPair, KeyUsagePurpose,
    };

    use super::*;

    /// Parameters of an end-entity certificate that the C2PA certificate
    /// profile accepts: the key usage of signing, the EKU of C2PA claim
    /// signing, and an authority key identifier.
    fn end_entity_params(common_name: &str) -> CertificateParams {
        let mut params =
            CertificateParams::new(vec!["localhost".to_string()]).expect("test params");
        params
            .distinguished_name
            .push(DnType::CommonName, common_name);
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::Other(vec![
            1, 3, 6, 1, 4, 1, 62558, 2, 1,
        ])];
        params.use_authority_key_identifier_extension = true;
        params
    }

    /// A JPEG photo for the tests, large enough that its data is bigger than
    /// the credentials that are added to it.
    pub(crate) fn test_jpeg() -> Vec<u8> {
        // Pixels that vary, so the JPEG data is not tiny.
        let image = image::RgbImage::from_fn(256, 256, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8])
        });
        let mut bytes = Cursor::new(Vec::new());
        image
            .write_to(&mut bytes, image::ImageFormat::Jpeg)
            .expect("test JPEG can be written");
        bytes.into_inner()
    }

    /// A self-signed certificate and its key, as PEM.
    pub(crate) fn self_signed_cert(common_name: &str) -> (String, String) {
        let key =
            KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("test key can be made");
        let cert = end_entity_params(common_name)
            .self_signed(&key)
            .expect("test certificate");
        (cert.pem(), key.serialize_pem())
    }

    /// A certificate authority, and a certificate signed by it: the chain as
    /// PEM, the key of the certificate as PEM, and the CA as PEM.
    pub(crate) fn ca_and_cert(common_name: &str) -> (String, String, String) {
        let ca_key = KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("test CA key");
        let mut ca_params =
            CertificateParams::new(vec!["localhost".to_string()]).expect("test CA params");
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        ca_params
            .distinguished_name
            .push(DnType::CommonName, "Lumenark Test CA");
        ca_params.key_usages = vec![
            KeyUsagePurpose::KeyCertSign,
            KeyUsagePurpose::DigitalSignature,
        ];
        ca_params.use_authority_key_identifier_extension = true;
        let ca_cert = ca_params.self_signed(&ca_key).expect("test CA certificate");

        let key = KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("test key");
        let issuer = Issuer::new(ca_params, ca_key);
        let cert = end_entity_params(common_name)
            .signed_by(&key, &issuer)
            .expect("test certificate");
        // The chain given to the signer: the certificate, then its issuer.
        let chain = format!("{}{}", cert.pem(), ca_cert.pem());
        (chain, key.serialize_pem(), ca_cert.pem())
    }

    /// Signs a JPEG with the given certificate and returns the signed file.
    /// Trust is not checked while signing: the certificates of the tests are
    /// not on any trust list, and checking them is what the tests below do.
    pub(crate) fn sign_jpeg(
        jpeg: &[u8],
        cert_pem: &str,
        key_pem: &str,
        generator: &str,
        actions: Vec<Action>,
    ) -> Vec<u8> {
        let signer = c2pa::create_signer::from_keys(
            cert_pem.as_bytes(),
            key_pem.as_bytes(),
            SigningAlg::Es256,
            None,
        )
        .expect("test signer");
        let settings = Settings::new()
            .with_value("verify.verify_trust", false)
            .expect("test settings");
        let context = Context::new()
            .with_settings(settings)
            .expect("test context");
        let mut builder = Builder::from_context(context);
        // The first action of a manifest must be created or opened.
        builder.set_intent(c2pa::BuilderIntent::Edit);
        let mut info = ClaimGeneratorInfo::default();
        info.name = generator.to_string();
        builder.set_claim_generator_info(info);
        for action in actions {
            builder.add_action(action).expect("test action");
        }
        let mut source = Cursor::new(jpeg.to_vec());
        let mut dest = Cursor::new(Vec::new());
        builder
            .sign(signer.as_ref(), "jpeg", &mut source, &mut dest)
            .expect("test JPEG can be signed");
        dest.into_inner()
    }

    pub(crate) fn write_temp(dir: &tempfile::TempDir, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).expect("test file can be written");
        path
    }

    pub(crate) fn trust_with(signers_pem: &str) -> TrustLists {
        TrustLists {
            signers_pem: signers_pem.to_string(),
            time_stamps_pem: String::new(),
            issue_date: "2026-01-01".to_string(),
        }
    }

    /// The offset of the credentials in a signed file, found by the name of
    /// the claim generator that the tests sign with.
    fn credentials_offset(signed: &[u8]) -> usize {
        let marker = b"lumenark-test";
        signed
            .windows(marker.len())
            .position(|window| window == marker)
            .expect("signed file contains its claim generator")
    }

    #[test]
    fn photo_without_credentials_shows_none() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = write_temp(&dir, "photo.jpg", &test_jpeg());
        assert_eq!(
            read_credentials(&path, &bundled_trust_lists()),
            CredentialsState::None
        );
    }

    #[test]
    fn has_credentials_finds_signed_photos_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        let plain = write_temp(&dir, "plain.jpg", &test_jpeg());
        assert!(!has_credentials(&plain));

        let (cert, key) = self_signed_cert("Signer");
        let signed = sign_jpeg(&test_jpeg(), &cert, &key, "lumenark-test", Vec::new());
        let signed_path = write_temp(&dir, "signed.jpg", &signed);
        assert!(has_credentials(&signed_path));

        // A format that cannot contain readable credentials counts as none.
        let other = write_temp(&dir, "photo.xyz", b"not a photo");
        assert!(!has_credentials(&other));
    }

    #[test]
    fn unsupported_format_shows_none() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = write_temp(&dir, "photo.xyz", b"not a photo");
        assert_eq!(
            read_credentials(&path, &bundled_trust_lists()),
            CredentialsState::None
        );
    }

    #[test]
    fn file_that_cannot_be_read_is_unreadable() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = write_temp(&dir, "broken.jpg", b"this is not a JPEG file");
        assert_eq!(
            read_credentials(&path, &bundled_trust_lists()),
            CredentialsState::Unreadable
        );
    }

    #[test]
    fn signed_by_unknown_signer() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (cert, key) = self_signed_cert("Unknown Signer");
        let signed = sign_jpeg(&test_jpeg(), &cert, &key, "lumenark-test", Vec::new());
        let path = write_temp(&dir, "signed.jpg", &signed);
        let state = read_credentials(&path, &bundled_trust_lists());
        let CredentialsState::Present(credentials) = state else {
            panic!("expected credentials, got {state:?}");
        };
        assert_eq!(credentials.signature, SignatureState::UnknownSigner);
        assert_eq!(credentials.signer.as_deref(), Some("Unknown Signer"));
        assert_eq!(credentials.generator.as_deref(), Some("lumenark-test"));
        assert_eq!(credentials.trust_list_date, BUNDLED_TRUST_LIST_DATE);
        // The intent of the test signer opens the photo.
        assert_eq!(credentials.actions, vec!["c2pa.opened".to_string()]);
        assert!(!credentials.ai_used);
    }

    #[test]
    fn signed_by_trusted_signer() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (chain, key, ca_pem) = ca_and_cert("Trusted Signer");
        let signed = sign_jpeg(&test_jpeg(), &chain, &key, "lumenark-test", Vec::new());
        let path = write_temp(&dir, "signed.jpg", &signed);
        let state = read_credentials(&path, &trust_with(&ca_pem));
        let CredentialsState::Present(credentials) = state else {
            panic!("expected credentials, got {state:?}");
        };
        assert_eq!(credentials.signature, SignatureState::Trusted);
        assert_eq!(credentials.signer.as_deref(), Some("Trusted Signer"));
        assert_eq!(credentials.trust_list_date, "2026-01-01");
    }

    #[test]
    fn changed_after_signing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (cert, key) = self_signed_cert("Signer");
        let mut signed = sign_jpeg(&test_jpeg(), &cert, &key, "lumenark-test", Vec::new());
        // Change one byte of the photo, far away from its credentials.
        let offset = if credentials_offset(&signed) > signed.len() / 2 {
            100
        } else {
            signed.len() - 100
        };
        signed[offset] ^= 0xFF;
        let path = write_temp(&dir, "changed.jpg", &signed);
        let state = read_credentials(&path, &bundled_trust_lists());
        let CredentialsState::Present(credentials) = state else {
            panic!("expected credentials, got {state:?}");
        };
        assert_eq!(credentials.signature, SignatureState::ChangedAfterSigning);
    }

    #[test]
    fn damaged_credentials_are_unreadable() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (cert, key) = self_signed_cert("Signer");
        let mut signed = sign_jpeg(&test_jpeg(), &cert, &key, "lumenark-test", Vec::new());
        // Destroy the structure of the credentials, not just their content.
        let offset = credentials_offset(&signed);
        for byte in &mut signed[offset - 8..offset + 8] {
            *byte = 0xFF;
        }
        let path = write_temp(&dir, "damaged.jpg", &signed);
        let state = read_credentials(&path, &bundled_trust_lists());
        assert!(
            matches!(
                state,
                CredentialsState::Unreadable | CredentialsState::Present(_)
            ),
            "damaged credentials must not pass as valid, got {state:?}"
        );
        if let CredentialsState::Present(credentials) = state {
            assert_eq!(credentials.signature, SignatureState::ChangedAfterSigning);
        }
    }

    #[test]
    fn a_compressed_manifest_larger_than_the_limit_is_unreadable() {
        let (chain, key, _ca_pem) = ca_and_cert("Signer");
        let signer = c2pa::create_signer::from_keys(
            chain.as_bytes(),
            key.as_bytes(),
            SigningAlg::Es256,
            None,
        )
        .expect("test signer");
        // Signing compresses the manifest store and has no size limit; the
        // limit is applied when the store is decompressed while reading.
        let settings = Settings::new()
            .with_value("verify.verify_trust", false)
            .and_then(|s| s.with_value("core.prefer_compress_manifests", true))
            .expect("test settings");
        let context = Context::new()
            .with_settings(settings)
            .expect("test context");
        let mut builder = Builder::from_context(context);
        builder.set_intent(c2pa::BuilderIntent::Edit);
        // An assertion that makes the decompressed store larger than 8 MB.
        let large = serde_json::json!({ "data": "x".repeat(9 * 1024 * 1024) });
        builder
            .add_assertion_json("lumenark.test.large", &large)
            .expect("test assertion");
        let mut source = Cursor::new(test_jpeg());
        let mut dest = Cursor::new(Vec::new());
        builder
            .sign(signer.as_ref(), "jpeg", &mut source, &mut dest)
            .expect("test JPEG can be signed");
        let dir = tempfile::tempdir().expect("tempdir");
        let path = write_temp(&dir, "large.jpg", &dest.into_inner());
        // Reading decompresses the store with the limit; a larger store
        // counts as unreadable.
        let state = read_credentials(&path, &bundled_trust_lists());
        assert!(
            matches!(state, CredentialsState::Unreadable),
            "a too large manifest must not be read, got {state:?}"
        );
    }

    #[test]
    fn actions_and_ai_use_are_read() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (cert, key) = self_signed_cert("Signer");
        let actions = vec![
            Action::new("c2pa.color_adjusted"),
            Action::new("c2pa.ai.inference")
                .set_source_type(DigitalSourceType::TrainedAlgorithmicMedia),
        ];
        let signed = sign_jpeg(&test_jpeg(), &cert, &key, "lumenark-test", actions);
        let path = write_temp(&dir, "signed.jpg", &signed);
        let state = read_credentials(&path, &bundled_trust_lists());
        let CredentialsState::Present(credentials) = state else {
            panic!("expected credentials, got {state:?}");
        };
        assert_eq!(
            credentials.actions,
            vec![
                // The intent of the test signer opens the photo first.
                "c2pa.opened".to_string(),
                "c2pa.color_adjusted".to_string(),
                "c2pa.ai.inference".to_string()
            ]
        );
        assert!(credentials.ai_used);
    }

    #[test]
    fn long_texts_are_cut() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (cert, key) = self_signed_cert("Signer");
        let long_name = "n".repeat(MAX_TEXT_LEN * 2);
        let signed = sign_jpeg(&test_jpeg(), &cert, &key, &long_name, Vec::new());
        let path = write_temp(&dir, "signed.jpg", &signed);
        let state = read_credentials(&path, &bundled_trust_lists());
        let CredentialsState::Present(credentials) = state else {
            panic!("expected credentials, got {state:?}");
        };
        let expected: String = long_name.chars().take(MAX_TEXT_LEN).collect();
        assert_eq!(credentials.generator.as_deref(), Some(expected.as_str()));
    }
}
