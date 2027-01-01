//! Panics of the app are in its log. This is alone in its program, because all tests in one share
//! what happens at a panic.

use std::sync::Arc;

use lumenark_services::ProblemLog;

#[test]
fn a_panic_is_in_the_log_of_the_crash() {
    let folder = tempfile::tempdir().unwrap();
    let log = Arc::new(ProblemLog::start(folder.path()).unwrap());
    log.record_panics();
    let number = 7;
    let thread = std::thread::Builder::new()
        .name("decoder".into())
        .spawn(move || panic!("broken photo {number}"))
        .unwrap();
    assert!(thread.join().is_err());

    let text = log.text().unwrap();
    assert!(text.contains("PANIC in the thread \"decoder\" at "));
    assert!(text.contains("problem_log.rs:"));
    assert!(text.contains("broken photo 7\n"));
    // The stack
    assert!(text.contains("a_panic_is_in_the_log_of_the_crash"));
}
