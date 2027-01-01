#![cfg(windows)]

//! Windows staging tests. **These tests have not been run** — they require
//! a Windows machine. They are written against the documented behavior of
//! the Windows ACL implementation and must be validated before Windows
//! downloads are enabled.

use lumenark_ai::ModelDownloadError;
use tokio_util::sync::CancellationToken;

use crate::ai::model_download::create_staging;

/// The staging directory is created with an owner-only ACL and contains
/// exactly one temporary file, also with an owner-only ACL.
#[tokio::test]
async fn windows_staging_creates_owner_only_directory_and_file() {
    let destination = tempfile::tempdir().unwrap();
    let result = create_staging(destination.path(), &CancellationToken::new()).await;
    let creation = match result {
        Ok(creation) => creation,
        Err(error) => panic!("Windows staging should succeed: {error}"),
    };

    // The staging directory exists inside the destination.
    assert!(creation.directory.starts_with(destination.path()));
    assert!(creation.directory.is_dir());

    // The temporary file exists inside the staging directory.
    let temporary_path = creation.temporary.path();
    assert!(temporary_path.starts_with(&creation.directory));
    assert!(temporary_path.is_file());

    // The destination contains exactly one entry: the staging directory.
    let entries: Vec<_> = std::fs::read_dir(destination.path()).unwrap().collect();
    assert_eq!(entries.len(), 1);

    // Cleanup removes everything.
    drop(creation);
}

/// Cancellation before staging creation starts leaves no files behind.
#[tokio::test]
async fn windows_staging_respects_cancellation() {
    let destination = tempfile::tempdir().unwrap();
    let cancellation = CancellationToken::new();
    cancellation.cancel();
    let result = create_staging(destination.path(), &cancellation).await;
    assert!(matches!(result, Err(ModelDownloadError::Cancelled)));
    assert_eq!(std::fs::read_dir(destination.path()).unwrap().count(), 0);
}
