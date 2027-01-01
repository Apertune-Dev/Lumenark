//! Updating the trust lists of Content Credentials (ADR-065).
//!
//! Updates are off by default: the app never connects on its own. When the
//! user turns them on, both lists are downloaded from the address where C2PA
//! publishes them, only over HTTPS, in the background, and never because a
//! photo is shown. The request contains nothing about photos, the user, or
//! the library. A new list is checked before it is used and replaces the old
//! one completely, so that signers that were taken off are not trusted any
//! more. If something fails, the list that was used before stays.
//!
//! Downloaded lists are stored next to the settings of this computer. A
//! downloaded list that is not newer than the one in use is not stored, so
//! that an older list never replaces a newer one. A settings profile contains
//! neither them nor the setting that turns updates on, so that another
//! person's profile does not cause connections.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::{TrustLists, bundled_trust_lists};

/// The address where C2PA publishes the trust lists. Only HTTPS is used.
pub const TRUST_LIST_BASE_URL: &str =
    "https://raw.githubusercontent.com/c2pa-org/conformance-public/main/trust-list";

/// Largest answer that is accepted for one file, in bytes. The lists of the
/// release are about 50 KB.
const MAX_LIST_BYTES: usize = 1024 * 1024;

/// The folder next to the settings of the computer in which downloaded lists
/// are stored.
const STORE_FOLDER: &str = "c2pa";

/// The file in `STORE_FOLDER` that holds the downloaded lists and their date.
const STORE_FILE: &str = "lists.json";

/// The setting for updating the trust lists. It belongs to this computer and
/// is not a part of settings profiles.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContentCredentialsSettings {
    /// Whether the app downloads newer trust lists. Off by default, because
    /// the app should not connect on its own.
    pub updates_enabled: bool,
    /// The last problem with an update, shown in the settings.
    pub last_update_error: Option<String>,
}

/// What is stored on disk after a successful update.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredLists {
    signers_pem: String,
    time_stamps_pem: String,
    /// Issue date of the signer list, from its JSON companion, as YYYY-MM-DD.
    issue_date: String,
}

/// The problem that kept a new list from being used.
#[derive(Debug, thiserror::Error)]
pub enum TrustListUpdateError {
    #[error("the address of the lists is not HTTPS")]
    NotHttps,
    #[error("the list could not be downloaded: {0}")]
    Download(String),
    #[error("the list is larger than {MAX_LIST_BYTES} bytes")]
    TooLarge,
    #[error("the list is not a list of certificates")]
    NotCertificates,
    #[error("the list has no issue date")]
    NoIssueDate,
    #[error("the new lists could not be stored: {0}")]
    Store(String),
    #[error("the downloaded lists could not be removed: {0}")]
    Remove(String),
}

fn store_path(config_dir: &Path) -> PathBuf {
    config_dir.join(STORE_FOLDER).join(STORE_FILE)
}

/// Reads the stored lists. `None` if there are none or they are damaged;
/// the bundled lists are used then.
fn load_stored(config_dir: &Path) -> Option<StoredLists> {
    let content = std::fs::read_to_string(store_path(config_dir)).ok()?;
    let stored: StoredLists = serde_json::from_str(&content).ok()?;
    // A hand-edited or damaged file must not be used. The full check against
    // the certificate profile happens when the lists are downloaded; here a
    // structural check is enough.
    for pem in [&stored.signers_pem, &stored.time_stamps_pem] {
        if pem.len() > MAX_LIST_BYTES || !pem.contains("-----BEGIN CERTIFICATE-----") {
            return None;
        }
    }
    if !valid_issue_date(&stored.issue_date) {
        return None;
    }
    Some(stored)
}

/// Whether the date is a real calendar date of the form YYYY-MM-DD, so that
/// dates compare as strings. A hand-edited store with another form is not
/// used.
fn valid_issue_date(date: &str) -> bool {
    date.len() == 10
        && date.chars().enumerate().all(|(index, c)| match index {
            4 | 7 => c == '-',
            _ => c.is_ascii_digit(),
        })
        && chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok()
}

/// The trust lists that are used: the downloaded ones if they are newer than
/// the bundled ones, otherwise the bundled ones. This only reads from disk
/// and never connects anywhere.
pub fn trust_lists(config_dir: &Path) -> TrustLists {
    let bundled = bundled_trust_lists();
    let Some(stored) = load_stored(config_dir) else {
        return bundled;
    };
    // ISO dates compare as strings. A downloaded list that is not newer than
    // the list of the release never replaces it.
    if stored.issue_date > bundled.issue_date {
        TrustLists {
            signers_pem: stored.signers_pem,
            time_stamps_pem: stored.time_stamps_pem,
            issue_date: stored.issue_date,
        }
    } else {
        bundled
    }
}

/// The outcome of an update of the trust lists.
#[derive(Debug, Clone)]
pub enum TrustListUpdate {
    /// A newer list was downloaded, checked, and stored; it is used now.
    Updated(TrustLists),
    /// The downloaded list is not newer than the one in use. Nothing was
    /// stored, and the lists in use are unchanged.
    NotNewer(TrustLists),
}

/// Downloads both lists from `base_url`, checks them, and stores them next to
/// the settings of the computer if they are newer than the lists in use.
/// Returns what changed.
///
/// `base_url` must be HTTPS. A plain HTTP address is accepted only on this
/// computer (loopback), for the tests with a local server; production always
/// passes [`TRUST_LIST_BASE_URL`].
pub async fn update_trust_lists(
    config_dir: &Path,
    base_url: &str,
) -> Result<TrustListUpdate, TrustListUpdateError> {
    if !is_allowed_address(base_url) {
        return Err(TrustListUpdateError::NotHttps);
    }
    let client = reqwest::Client::builder()
        // A redirect could lead to another host; the lists come from one address.
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|error| TrustListUpdateError::Download(error.to_string()))?;

    let signers_pem = download(&client, base_url, "C2PA-TRUST-LIST.pem").await?;
    let time_stamps_pem = download(&client, base_url, "C2PA-TSA-TRUST-LIST.pem").await?;
    let signers_json = download(&client, base_url, "C2PA-TRUST-LIST.json").await?;
    let time_stamps_json = download(&client, base_url, "C2PA-TSA-TRUST-LIST.json").await?;

    let date = issue_date(&signers_json)?;
    // The date of the time-stamp list is read too, so that a damaged companion
    // is noticed before the lists are used.
    issue_date(&time_stamps_json)?;

    let candidate = TrustLists {
        signers_pem: String::from_utf8(signers_pem)
            .map_err(|_| TrustListUpdateError::NotCertificates)?,
        time_stamps_pem: String::from_utf8(time_stamps_pem)
            .map_err(|_| TrustListUpdateError::NotCertificates)?,
        issue_date: date,
    };
    // The full check: the lists must load as trust anchors. This is the same
    // check that reading credentials does with them.
    super::context(&candidate).map_err(|_| TrustListUpdateError::NotCertificates)?;

    // The app uses the newest list that it has. A downloaded list that is not
    // newer than the one in use changes nothing and is not stored, so that an
    // older list never replaces a newer one.
    let in_use = trust_lists(config_dir);
    if candidate.issue_date <= in_use.issue_date {
        return Ok(TrustListUpdate::NotNewer(in_use));
    }
    store(config_dir, &candidate)?;
    Ok(TrustListUpdate::Updated(candidate))
}

/// Removes the downloaded lists, so that the lists of the release are used
/// again. This is what turning updates off does; a missing store is not an
/// error.
pub fn remove_stored_trust_lists(config_dir: &Path) -> Result<(), TrustListUpdateError> {
    match std::fs::remove_file(store_path(config_dir)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(TrustListUpdateError::Remove(error.to_string())),
    }
}

/// Whether the address is HTTPS, or plain HTTP on this computer for tests.
fn is_allowed_address(base_url: &str) -> bool {
    if base_url.starts_with("https://") {
        return true;
    }
    let Ok(url) = reqwest::Url::parse(base_url) else {
        return false;
    };
    url.scheme() == "http"
        && url
            .host_str()
            .is_some_and(|host| host == "localhost" || host == "127.0.0.1" || host == "::1")
}

/// Downloads one file, with a limit for its size.
async fn download(
    client: &reqwest::Client,
    base_url: &str,
    name: &str,
) -> Result<Vec<u8>, TrustListUpdateError> {
    let url = format!("{}/{}", base_url.trim_end_matches('/'), name);
    let response = client
        .get(&url)
        .header(reqwest::header::USER_AGENT, "Lumenark")
        .send()
        .await
        .map_err(|error| TrustListUpdateError::Download(error.to_string()))?;
    if !response.status().is_success() {
        return Err(TrustListUpdateError::Download(format!(
            "the server answered with {}",
            response.status()
        )));
    }
    let mut bytes = Vec::new();
    let mut response = response;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| TrustListUpdateError::Download(error.to_string()))?
    {
        if bytes.len() + chunk.len() > MAX_LIST_BYTES {
            return Err(TrustListUpdateError::TooLarge);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// The issue date of a list, from its JSON companion, as YYYY-MM-DD.
fn issue_date(json: &[u8]) -> Result<String, TrustListUpdateError> {
    let value: serde_json::Value =
        serde_json::from_slice(json).map_err(|_| TrustListUpdateError::NoIssueDate)?;
    let raw = value
        .pointer("/LoTE/ListAndSchemeInformation/ListIssueDateTime")
        .and_then(serde_json::Value::as_str)
        .ok_or(TrustListUpdateError::NoIssueDate)?;
    let date = raw.get(..10).ok_or(TrustListUpdateError::NoIssueDate)?;
    // YYYY-MM-DD, so that dates compare as strings.
    if !valid_issue_date(date) {
        return Err(TrustListUpdateError::NoIssueDate);
    }
    Ok(date.to_string())
}

/// Stores the lists atomically: the new file is written next to the old one
/// and renamed over it, so that a broken write leaves the old lists in place.
fn store(config_dir: &Path, lists: &TrustLists) -> Result<(), TrustListUpdateError> {
    let folder = config_dir.join(STORE_FOLDER);
    std::fs::create_dir_all(&folder)
        .map_err(|error| TrustListUpdateError::Store(error.to_string()))?;
    let stored = StoredLists {
        signers_pem: lists.signers_pem.clone(),
        time_stamps_pem: lists.time_stamps_pem.clone(),
        issue_date: lists.issue_date.clone(),
    };
    let content = serde_json::to_string(&stored)
        .map_err(|error| TrustListUpdateError::Store(error.to_string()))?;
    let mut temporary = tempfile::NamedTempFile::new_in(&folder)
        .map_err(|error| TrustListUpdateError::Store(error.to_string()))?;
    use std::io::Write;
    temporary
        .write_all(content.as_bytes())
        .map_err(|error| TrustListUpdateError::Store(error.to_string()))?;
    temporary
        .persist(store_path(config_dir))
        .map_err(|error| TrustListUpdateError::Store(error.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    use super::super::tests::{ca_and_cert, sign_jpeg, test_jpeg, write_temp};
    use super::super::{
        BUNDLED_TRUST_LIST_DATE, CredentialsState, SignatureState, read_credentials,
    };
    use super::*;

    /// One answer of the fake server.
    #[derive(Clone)]
    enum Answer {
        Ok(Vec<u8>),
        Status(u16),
        /// Announces a longer body, writes only part of it, and hangs up.
        Truncated(Vec<u8>),
    }

    #[derive(Default)]
    struct FakeServer {
        answers: HashMap<String, Answer>,
        requests: Vec<String>,
    }

    impl FakeServer {
        /// Serves both lists and their JSON companions with the given
        /// certificates and issue date.
        fn serve_lists(&mut self, signers_pem: &str, time_stamps_pem: &str, date: &str) {
            for (name, pem) in [
                ("C2PA-TRUST-LIST.pem", signers_pem),
                ("C2PA-TSA-TRUST-LIST.pem", time_stamps_pem),
            ] {
                self.answers
                    .insert(format!("/{name}"), Answer::Ok(pem.as_bytes().to_vec()));
            }
            for name in ["C2PA-TRUST-LIST.json", "C2PA-TSA-TRUST-LIST.json"] {
                self.answers
                    .insert(format!("/{name}"), Answer::Ok(list_json(date)));
            }
        }
    }

    /// The JSON companion of a list, with its issue date.
    fn list_json(date: &str) -> Vec<u8> {
        format!(
            r#"{{"LoTE":{{"ListAndSchemeInformation":{{"ListIssueDateTime":"{date}T14:59:47Z"}}}}}}"#
        )
        .into_bytes()
    }

    /// Starts a server on this computer and returns it with its base URL.
    fn start_server() -> (Arc<Mutex<FakeServer>>, String) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("test server binds");
        let port = listener.local_addr().expect("test server address").port();
        let server = Arc::new(Mutex::new(FakeServer::default()));
        let shared = Arc::clone(&server);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let Ok(clone) = stream.try_clone() else {
                    continue;
                };
                let mut reader = BufReader::new(clone);
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    continue;
                }
                // Read the remaining headers; the requests have no body.
                loop {
                    let mut header = String::new();
                    match reader.read_line(&mut header) {
                        Ok(0) | Err(_) => break,
                        Ok(_) if header == "\r\n" => break,
                        Ok(_) => {}
                    }
                }
                let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
                let answer = {
                    let mut server = shared.lock().expect("test server lock");
                    server.requests.push(path.clone());
                    server.answers.get(&path).cloned()
                };
                let head = |status: u16, len: usize| {
                    format!(
                        "HTTP/1.1 {status} X\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n"
                    )
                };
                match answer {
                    Some(Answer::Ok(body)) => {
                        let _ = stream.write_all(head(200, body.len()).as_bytes());
                        let _ = stream.write_all(&body);
                    }
                    Some(Answer::Status(status)) => {
                        let _ = stream.write_all(head(status, 0).as_bytes());
                    }
                    Some(Answer::Truncated(body)) => {
                        let _ = stream.write_all(head(200, body.len() + 100).as_bytes());
                        let _ = stream.write_all(&body[..body.len() / 2]);
                        // Hang up without the rest of the announced body.
                    }
                    None => {
                        let _ = stream.write_all(head(404, 0).as_bytes());
                    }
                }
            }
        });
        (server, format!("http://127.0.0.1:{port}"))
    }

    #[test]
    fn only_https_is_allowed_outside_this_computer() {
        assert!(is_allowed_address("https://example.com/lists"));
        assert!(is_allowed_address(TRUST_LIST_BASE_URL));
        assert!(is_allowed_address("http://127.0.0.1:8080/lists"));
        assert!(is_allowed_address("http://localhost:8080/lists"));
        assert!(!is_allowed_address("http://example.com/lists"));
        assert!(!is_allowed_address("ftp://example.com/lists"));
        assert!(!is_allowed_address("not an url"));
    }

    #[tokio::test]
    async fn http_address_is_rejected_outside_loopback() {
        let dir = tempfile::tempdir().expect("tempdir");
        let result = update_trust_lists(dir.path(), "http://example.com/lists").await;
        assert!(matches!(result, Err(TrustListUpdateError::NotHttps)));
    }

    #[test]
    fn without_an_update_the_bundled_lists_are_used() {
        let dir = tempfile::tempdir().expect("tempdir");
        let lists = trust_lists(dir.path());
        assert_eq!(lists.issue_date, BUNDLED_TRUST_LIST_DATE);
        assert_eq!(lists.signers_pem, bundled_trust_lists().signers_pem);
        // Reading the lists only touches the disk, never the network, and
        // stores nothing.
        assert!(!store_path(dir.path()).exists());
    }

    #[test]
    fn reading_the_lists_never_connects() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, _base_url) = start_server();
        // Reading the lists is the path that is used while updates are off;
        // it only touches the disk and never asks the server anything.
        let _ = trust_lists(dir.path());
        let _ = bundled_trust_lists();
        assert!(
            server.lock().expect("test server lock").requests.is_empty(),
            "reading the lists must not connect"
        );
    }

    #[tokio::test]
    async fn update_downloads_and_uses_newer_lists() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        let (chain, key, ca_pem) = ca_and_cert("Test Signer");
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem, &ca_pem, "2027-06-01");

        let update = update_trust_lists(dir.path(), &base_url)
            .await
            .expect("update succeeds");
        let TrustListUpdate::Updated(lists) = update else {
            panic!("expected a newer list, got {update:?}");
        };
        assert_eq!(lists.issue_date, "2027-06-01");
        assert_eq!(lists.signers_pem, ca_pem);
        // The stored lists are the ones that are used now.
        assert_eq!(trust_lists(dir.path()).issue_date, "2027-06-01");

        // A photo signed by this signer is trusted now.
        let signed = sign_jpeg(&test_jpeg(), &chain, &key, "lumenark-test", Vec::new());
        let path = write_temp(&dir, "signed.jpg", &signed);
        let state = read_credentials(&path, &trust_lists(dir.path()));
        let CredentialsState::Present(credentials) = state else {
            panic!("expected credentials, got {state:?}");
        };
        assert_eq!(credentials.signature, SignatureState::Trusted);
        assert_eq!(credentials.trust_list_date, "2027-06-01");
    }

    #[tokio::test]
    async fn a_signer_that_is_taken_off_is_no_longer_trusted() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        let (chain_a, key_a, ca_pem_a) = ca_and_cert("Signer A");
        let (_chain_b, _key_b, ca_pem_b) = ca_and_cert("Signer B");
        let signed = sign_jpeg(&test_jpeg(), &chain_a, &key_a, "lumenark-test", Vec::new());
        let path = write_temp(&dir, "signed.jpg", &signed);

        // First the list with signer A.
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem_a, &ca_pem_a, "2027-06-01");
        update_trust_lists(dir.path(), &base_url)
            .await
            .expect("first update succeeds");
        let state = read_credentials(&path, &trust_lists(dir.path()));
        let CredentialsState::Present(credentials) = state else {
            panic!("expected credentials, got {state:?}");
        };
        assert_eq!(credentials.signature, SignatureState::Trusted);

        // Then a newer list without signer A. It replaces the old one
        // completely, so A is not trusted any more.
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem_b, &ca_pem_b, "2027-07-01");
        update_trust_lists(dir.path(), &base_url)
            .await
            .expect("second update succeeds");
        let lists = trust_lists(dir.path());
        assert_eq!(lists.issue_date, "2027-07-01");
        assert!(!lists.signers_pem.contains("Signer A"));
        let state = read_credentials(&path, &lists);
        let CredentialsState::Present(credentials) = state else {
            panic!("expected credentials, got {state:?}");
        };
        assert_eq!(credentials.signature, SignatureState::UnknownSigner);
    }

    #[tokio::test]
    async fn a_damaged_list_keeps_the_old_one() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        let (_chain, _key, ca_pem) = ca_and_cert("Signer");
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem, &ca_pem, "2027-06-01");
        update_trust_lists(dir.path(), &base_url)
            .await
            .expect("first update succeeds");

        // A damaged list is refused, and the lists from before stay.
        server.lock().expect("test server lock").answers.insert(
            "/C2PA-TRUST-LIST.pem".to_string(),
            Answer::Ok(b"this is not a certificate".to_vec()),
        );
        let result = update_trust_lists(dir.path(), &base_url).await;
        assert!(matches!(result, Err(TrustListUpdateError::NotCertificates)));
        assert_eq!(trust_lists(dir.path()).issue_date, "2027-06-01");
    }

    #[tokio::test]
    async fn a_too_large_list_is_rejected() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        server.lock().expect("test server lock").answers.insert(
            "/C2PA-TRUST-LIST.pem".to_string(),
            Answer::Ok(vec![b'x'; MAX_LIST_BYTES + 1]),
        );
        let result = update_trust_lists(dir.path(), &base_url).await;
        assert!(matches!(result, Err(TrustListUpdateError::TooLarge)));
        assert_eq!(trust_lists(dir.path()).issue_date, BUNDLED_TRUST_LIST_DATE);
    }

    #[tokio::test]
    async fn a_server_error_is_rejected() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        let (_chain, _key, ca_pem) = ca_and_cert("Signer");
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem, &ca_pem, "2027-06-01");
        server
            .lock()
            .expect("test server lock")
            .answers
            .insert("/C2PA-TRUST-LIST.pem".to_string(), Answer::Status(500));
        let result = update_trust_lists(dir.path(), &base_url).await;
        assert!(matches!(result, Err(TrustListUpdateError::Download(_))));
        assert_eq!(trust_lists(dir.path()).issue_date, BUNDLED_TRUST_LIST_DATE);
    }

    #[tokio::test]
    async fn an_interrupted_download_is_rejected() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        let (_chain, _key, ca_pem) = ca_and_cert("Signer");
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem, &ca_pem, "2027-06-01");
        server.lock().expect("test server lock").answers.insert(
            "/C2PA-TRUST-LIST.pem".to_string(),
            Answer::Truncated(ca_pem.as_bytes().to_vec()),
        );
        let result = update_trust_lists(dir.path(), &base_url).await;
        assert!(matches!(result, Err(TrustListUpdateError::Download(_))));
        assert_eq!(trust_lists(dir.path()).issue_date, BUNDLED_TRUST_LIST_DATE);
    }

    #[tokio::test]
    async fn a_list_without_an_issue_date_is_rejected() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        let (_chain, _key, ca_pem) = ca_and_cert("Signer");
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem, &ca_pem, "2027-06-01");
        server.lock().expect("test server lock").answers.insert(
            "/C2PA-TRUST-LIST.json".to_string(),
            Answer::Ok(b"{}".to_vec()),
        );
        let result = update_trust_lists(dir.path(), &base_url).await;
        assert!(matches!(result, Err(TrustListUpdateError::NoIssueDate)));
        assert_eq!(trust_lists(dir.path()).issue_date, BUNDLED_TRUST_LIST_DATE);
    }

    #[tokio::test]
    async fn a_downloaded_list_that_is_not_newer_is_not_used() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        let (_chain, _key, ca_pem) = ca_and_cert("Signer");
        // Older than the bundled lists of the release.
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem, &ca_pem, "2020-01-01");
        let update = update_trust_lists(dir.path(), &base_url)
            .await
            .expect("update succeeds");
        // The list of the release is newer, so it stays in use, and the
        // older list is not even stored.
        assert!(matches!(update, TrustListUpdate::NotNewer(_)));
        assert_eq!(trust_lists(dir.path()).issue_date, BUNDLED_TRUST_LIST_DATE);
        assert!(!store_path(dir.path()).exists());
    }

    #[tokio::test]
    async fn an_older_list_does_not_replace_a_newer_downloaded_one() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        let (_chain, _key, ca_pem) = ca_and_cert("Signer");
        // A first update stores a list that is newer than the release.
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem, &ca_pem, "2027-06-01");
        let first = update_trust_lists(dir.path(), &base_url)
            .await
            .expect("first update succeeds");
        assert!(matches!(first, TrustListUpdate::Updated(_)));

        // The same date again is not newer; nothing changes.
        let same = update_trust_lists(dir.path(), &base_url)
            .await
            .expect("update succeeds");
        assert!(matches!(same, TrustListUpdate::NotNewer(_)));
        assert_eq!(trust_lists(dir.path()).issue_date, "2027-06-01");

        // An older list does not replace the newer downloaded one either.
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem, &ca_pem, "2027-05-01");
        let older = update_trust_lists(dir.path(), &base_url)
            .await
            .expect("update succeeds");
        assert!(matches!(older, TrustListUpdate::NotNewer(_)));
        assert_eq!(trust_lists(dir.path()).issue_date, "2027-06-01");
        // The stored list is still the newer one.
        let stored = load_stored(dir.path()).expect("stored lists");
        assert_eq!(stored.issue_date, "2027-06-01");
    }

    #[tokio::test]
    async fn turning_updates_off_goes_back_to_the_release_list() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (server, base_url) = start_server();
        let (_chain, _key, ca_pem) = ca_and_cert("Signer");
        server
            .lock()
            .expect("test server lock")
            .serve_lists(&ca_pem, &ca_pem, "2027-06-01");
        let update = update_trust_lists(dir.path(), &base_url)
            .await
            .expect("update succeeds");
        assert!(matches!(update, TrustListUpdate::Updated(_)));
        assert_eq!(trust_lists(dir.path()).issue_date, "2027-06-01");

        // Turning updates off removes the downloaded lists; the lists of the
        // release are used again. Removing once more is not an error.
        remove_stored_trust_lists(dir.path()).expect("removal succeeds");
        assert_eq!(trust_lists(dir.path()).issue_date, BUNDLED_TRUST_LIST_DATE);
        assert!(!store_path(dir.path()).exists());
        remove_stored_trust_lists(dir.path()).expect("removal without store succeeds");
    }

    #[tokio::test]
    async fn a_damaged_store_falls_back_to_the_bundled_lists() {
        let dir = tempfile::tempdir().expect("tempdir");
        let folder = dir.path().join(STORE_FOLDER);
        std::fs::create_dir_all(&folder).expect("store folder");
        std::fs::write(store_path(dir.path()), b"not json").expect("damaged store");
        assert_eq!(trust_lists(dir.path()).issue_date, BUNDLED_TRUST_LIST_DATE);

        // A store whose lists are not certificates is not used either.
        let stored = StoredLists {
            signers_pem: "no certificate here".to_string(),
            time_stamps_pem: "no certificate here".to_string(),
            issue_date: "2027-06-01".to_string(),
        };
        std::fs::write(
            store_path(dir.path()),
            serde_json::to_string(&stored).expect("store json"),
        )
        .expect("damaged store");
        assert_eq!(trust_lists(dir.path()).issue_date, BUNDLED_TRUST_LIST_DATE);

        // A hand-edited store whose date is not YYYY-MM-DD is not used
        // either, even if it would win by string comparison.
        let (_chain, _key, ca_pem) = ca_and_cert("Signer");
        let stored = StoredLists {
            signers_pem: ca_pem.clone(),
            time_stamps_pem: ca_pem,
            issue_date: "9999-99-99".to_string(),
        };
        std::fs::write(
            store_path(dir.path()),
            serde_json::to_string(&stored).expect("store json"),
        )
        .expect("damaged store");
        assert_eq!(trust_lists(dir.path()).issue_date, BUNDLED_TRUST_LIST_DATE);
    }
}
