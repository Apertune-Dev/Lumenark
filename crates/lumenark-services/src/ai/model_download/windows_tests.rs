//! What only Windows does when it stores a model. `tests.rs` has the rest, which also runs on Windows.

use std::path::Path;

use tokio_util::sync::CancellationToken;

use crate::ai::model_download::create_staging;
use crate::ai::model_download::windows::{
    Access, access_list_of, is_owner_only, verbatim, verify_owner_only,
};

const FILE: &str = "D:P(A;;FA;;;S-1-5-21-1)";

#[tokio::test]
async fn only_the_user_can_access_a_model_also_in_a_long_path() {
    let root = tempfile::tempdir().unwrap();
    for destination in [root.path().join("a"), root.path().join("b".repeat(200))] {
        std::fs::create_dir(&destination).unwrap();
        assert!(verify_owner_only(&destination, Access::Directory).is_err());

        let creation = create_staging(&destination, &CancellationToken::new())
            .await
            .unwrap();
        verify_owner_only(&creation.directory, Access::Directory).unwrap();
        verify_owner_only(creation.temporary.path(), Access::File).unwrap();

        let (file, path) = creation.temporary.into_parts();
        drop((file, path, creation.identity));
        creation.io.persist("model.onnx").unwrap();
        creation.io.cleanup_directory().unwrap();
        drop(creation.io);
        let model = destination.join("model.onnx");
        verify_owner_only(&model, Access::File).unwrap();
        // The owner can be the group of administrators, whose files a normal start cannot read.
        let list = access_list_of(&model).unwrap();
        assert!(!list.contains(";;;OW)"), "{list}");
        assert!(!list.contains(";;;BA)"), "{list}");
        assert!(std::fs::read(&model).unwrap().is_empty());
        assert_eq!(std::fs::read_dir(&destination).unwrap().count(), 1);
    }
}

#[test]
fn other_access_lists_are_not_owner_only() {
    assert!(is_owner_only(FILE, FILE));
    assert!(is_owner_only("D:PAI(A;;FA;;;S-1-5-21-1)", FILE));
    for list in [
        "D:(A;;FA;;;S-1-5-21-1)",              // Not protected from inherited rights
        "D:P(A;;FA;;;WD)",                     // Everybody
        "D:P(A;;FA;;;S-1-5-21-1)(A;;FR;;;BU)", // Also other users
        "D:P",                                 // Nobody
        "D:NO_ACCESS_CONTROL",                 // No list, so everybody
        "",
    ] {
        assert!(!is_owner_only(list, FILE), "{list}");
    }
}

#[test]
fn paths_are_not_limited_in_length() {
    for (path, expected) in [
        (r"C:\models", r"\\?\C:\models"),
        (r"\\nas\photos\models", r"\\?\UNC\nas\photos\models"),
        (r"\\?\C:\models", r"\\?\C:\models"),
    ] {
        assert_eq!(verbatim(Path::new(path)), expected, "{path}");
    }
}
