use pretty_assertions::assert_eq;
use sigmaos_sync::{errno_str, quoteaf, sync_all, sync_arg, SyncMode};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

fn b(p: &Path) -> Vec<u8> {
    p.as_os_str().as_bytes().to_vec()
}

#[test]
fn sync_all_does_not_panic() {
    // Arrange / Act / Assert
    sync_all();
}

#[test]
fn sync_arg_file_succeeds() {
    // Arrange
    let p = std::env::temp_dir().join(format!("sigsync-{}", std::process::id()));
    fs::write(&p, b"data").unwrap();
    // Act
    let (ok, err) = sync_arg(SyncMode::File, &b(&p), b"sync");
    // Assert
    assert!(ok, "stderr: {}", String::from_utf8_lossy(&err));
    assert!(err.is_empty());
    let _ = fs::remove_file(&p);
}

#[test]
fn sync_arg_data_succeeds() {
    // Arrange
    let p = std::env::temp_dir().join(format!("sigsyncd-{}", std::process::id()));
    fs::write(&p, b"data").unwrap();
    // Act
    let (ok, err) = sync_arg(SyncMode::Data, &b(&p), b"sync");
    // Assert
    assert!(ok, "stderr: {}", String::from_utf8_lossy(&err));
    let _ = fs::remove_file(&p);
}

#[test]
fn sync_arg_missing_reports_prog_prefixed_error() {
    // Arrange / Act
    let (ok, err) = sync_arg(SyncMode::File, b"/nonexistent-sigsync", b"sync");
    // Assert
    assert!(!ok);
    assert_eq!(
        err,
        b"sync: error opening '/nonexistent-sigsync': No such file or directory\n"
    );
}

#[test]
fn errno_str_matches_strerror() {
    // Arrange / Act / Assert
    assert_eq!(errno_str(libc::ENOENT), b"No such file or directory");
}

#[test]
fn quoteaf_always_single_quotes() {
    // Arrange / Act / Assert
    assert_eq!(quoteaf(b"plain"), b"'plain'");
    assert_eq!(quoteaf(b"a b"), b"'a b'");
}
