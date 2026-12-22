use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::{fs, io};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Replaces the file at `path` in one step, so a crash cannot leave half of it behind.
pub(crate) fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let temp = path.with_file_name(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    fs::write(&temp, contents)?;
    fs::rename(&temp, path)
}
