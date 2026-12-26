#![cfg(windows)]

use lumenark_ai::ModelDownloadError;
use tokio_util::sync::CancellationToken;

use crate::ai::model_download::create_staging;

#[tokio::test]
async fn windows_staging_fails_closed_before_creating_files() {
    let destination = tempfile::tempdir().unwrap();
    let result = create_staging(destination.path(), &CancellationToken::new()).await;
    let error = match result {
        Err(error) => error,
        Ok(_) => panic!("Windows staging must fail closed until an owner-only ACL is implemented"),
    };

    assert!(matches!(&error, ModelDownloadError::UnsupportedPlatform(_)));
    assert!(error.public_message().contains("Owner-only"));
    assert_eq!(std::fs::read_dir(destination.path()).unwrap().count(), 0);
}
