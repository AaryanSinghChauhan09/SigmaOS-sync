use pretty_assertions::assert_eq;
use sigmaos_sync::{sync, sync_file};
use std::fs;

#[test]
fn sync_all_does_not_panic() {
    sync();
}

#[test]
fn sync_file_roundtrip() {
    let p = std::env::temp_dir().join(format!("sigsync-{}", std::process::id()));
    fs::write(&p, b"data").unwrap();
    sync_file(p.to_str().unwrap()).unwrap();
    assert_eq!(fs::read(&p).unwrap(), b"data");
    let _ = fs::remove_file(&p);
}

#[test]
fn sync_file_missing_errors() {
    assert!(sync_file("/nonexistent-sigsync").is_err());
}
