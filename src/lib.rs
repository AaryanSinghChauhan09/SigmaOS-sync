//! sync — commit filesystem caches to stable storage.
#![forbid(unsafe_code)]

/// Flush all filesystem buffers (sync(2)).
pub fn sync() {
    rustix::fs::sync();
}

/// Sync a single file (fsync(2)) — extra API for composability.
pub fn sync_file(path: &str) -> std::io::Result<()> {
    std::fs::File::open(path)?.sync_all()
}
