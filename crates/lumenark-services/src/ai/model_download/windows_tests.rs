//! What only Windows does when it stores a model. `tests.rs` has the rest, which also runs on Windows.

use tokio_util::sync::CancellationToken;

use crate::ai::model_download::create_staging;
use crate::ai::model_download::windows::{access_list, is_owner_only};

const DIRECTORY: &str = "D:P(A;OICI;FA;;;OW)";
const FILE: &str = "D:P(A;;FA;;;OW)";

#[tokio::test]
async fn only_the_owner_can_access_the_staging_directory_and_file() {
    let destination = tempfile::tempdir().unwrap();
    let inherited = access_list(destination.path()).unwrap();
    assert!(!is_owner_only(&inherited, DIRECTORY), "{inherited}");

    let creation = create_staging(destination.path(), &CancellationToken::new())
        .await
        .unwrap();
    let directory = access_list(&creation.directory).unwrap();
    assert!(is_owner_only(&directory, DIRECTORY), "{directory}");
    let file = access_list(creation.temporary.path()).unwrap();
    assert!(is_owner_only(&file, FILE), "{file}");

    let (file, path) = creation.temporary.into_parts();
    drop((file, path, creation.identity));
    creation.io.cleanup_temporary().unwrap();
    creation.io.cleanup_directory().unwrap();
    drop(creation.io);
    assert_eq!(std::fs::read_dir(destination.path()).unwrap().count(), 0);
}

#[test]
fn other_access_lists_are_not_owner_only() {
    assert!(is_owner_only(FILE, FILE));
    assert!(is_owner_only("D:PAI(A;;FA;;;OW)", FILE));
    for list in [
        "D:(A;;FA;;;OW)",              // Not protected from inherited rights
        "D:P(A;;FA;;;WD)",             // Everybody
        "D:P(A;;FA;;;OW)(A;;FR;;;BU)", // Also other users
        "D:P",                         // Nobody
        "D:NO_ACCESS_CONTROL",         // No list, so everybody
        "",
    ] {
        assert!(!is_owner_only(list, FILE), "{list}");
    }
}
