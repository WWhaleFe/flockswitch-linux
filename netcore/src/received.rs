//! Receipt history for files created by clipboard receives.
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};

pub const KEEP: usize = 20;
static MANIFEST_LOCK: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize)]
struct Receipt {
    at: u64,
    paths: Vec<PathBuf>,
}

/// Append one received batch and remove only paths in expired receipts.
/// Disk work belongs on the files worker, never the service loop.
pub fn record(config_dir: &Path, paths: &[PathBuf]) -> anyhow::Result<()> {
    let _guard = MANIFEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    fs::create_dir_all(config_dir)?;
    let manifest = config_dir.join("received.json");
    let mut receipts: Vec<Receipt> = match fs::read(&manifest) {
        Ok(data) => match serde_json::from_slice(&data) {
            Ok(receipts) => receipts,
            Err(e) => {
                log::warn!("received manifest could not be parsed: {e}");
                Vec::new()
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e.into()),
    };
    let paths = paths.iter().map(std::path::absolute).collect::<std::io::Result<Vec<_>>>()?;
    receipts.push(Receipt { at: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(), paths });
    let expired: Vec<_> = receipts.drain(..receipts.len().saturating_sub(KEEP)).collect();
    // Save before deleting so an interrupted write cannot destroy the previous manifest.
    let temp = config_dir.join("received.json.tmp");
    fs::write(&temp, serde_json::to_vec(&receipts)?)?;
    fs::rename(&temp, &manifest)?;
    for receipt in expired {
        for path in receipt.paths {
            // Relative entries from an invalid hand-written manifest are never trusted.
            if !path.is_absolute() || receipts.iter().any(|r| r.paths.iter().any(|p| p.starts_with(&path))) { continue; }
            if let Err(e) = remove_path(&path) {
                log::warn!("received cleanup {}: {e}", path.display());
            }
        }
    }
    Ok(())
}

pub(crate) fn remove_path(path: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => fs::remove_dir_all(path),
        Ok(meta) => {
            #[cfg(windows)]
            {
                use std::os::windows::fs::FileTypeExt;
                if meta.file_type().is_symlink_dir() { return fs::remove_dir(path); }
            }
            let _ = meta;
            fs::remove_file(path)
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// UTC filename without a platform-specific time API or an additional dependency.
pub(crate) fn image_name(seconds: u64) -> String {
    let days = (seconds / 86400) as i64 + 719468;
    let era = days / 146097;
    let doe = days - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    let time = seconds % 86400;
    format!("flockswitch-image-{year:04}{month:02}{day:02}-{:02}{:02}{:02}.png", time / 3600, time / 60 % 60, time % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            static SEQ: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!("flock-receipts-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    #[test]
    fn keeps_twenty_batches_and_only_removes_recorded_paths_across_folders() {
        let t = Temp::new();
        let old = t.0.join("old"); let new = t.0.join("new");
        fs::create_dir_all(&old).unwrap(); fs::create_dir_all(&new).unwrap();
        let unrelated = old.join("unrelated"); fs::write(&unrelated, b"keep").unwrap();
        let new_unrelated = new.join("unrelated"); fs::write(&new_unrelated, b"keep").unwrap();
        let folder = old.join("batch-folder"); fs::create_dir(&folder).unwrap();
        fs::write(folder.join("child"), b"old").unwrap();
        let first = old.join("first"); fs::write(&first, b"old").unwrap();
        record(&t.0, &[first.clone(), folder.clone()]).unwrap();
        for i in 0..KEEP {
            let path = new.join(i.to_string()); fs::write(&path, b"new").unwrap();
            record(&t.0, &[path]).unwrap();
        }
        assert!(!first.exists() && !folder.exists()); assert!(unrelated.exists() && new_unrelated.exists());
        let receipts: Vec<Receipt> = serde_json::from_slice(&fs::read(t.0.join("received.json")).unwrap()).unwrap();
        assert_eq!(receipts.len(), KEEP);
        assert!(receipts.iter().all(|r| r.paths.iter().all(|p| p.is_absolute() && p.exists())));
    }
    #[test]
    fn bad_manifest_deletes_nothing() {
        let t = Temp::new(); let file = t.0.join("untouched"); fs::write(&file, b"safe").unwrap();
        fs::write(t.0.join("received.json"), b"invalid").unwrap();
        record(&t.0, &[]).unwrap(); assert!(file.exists());
    }
    #[cfg(unix)]
    #[test]
    fn expired_symlink_never_deletes_target() {
        let t = Temp::new(); let outside = Temp::new();
        let target = outside.0.join("target"); fs::write(&target, b"safe").unwrap();
        let link = t.0.join("link"); std::os::unix::fs::symlink(&target, &link).unwrap();
        record(&t.0, std::slice::from_ref(&link)).unwrap();
        for _ in 0..KEEP { record(&t.0, &[]).unwrap(); }
        assert!(fs::symlink_metadata(link).is_err()); assert_eq!(fs::read(target).unwrap(), b"safe");
    }
    #[test]
    fn utc_image_filename() {
        assert_eq!(image_name(0), "flockswitch-image-19700101-000000.png");
        assert_eq!(image_name(1709210096), "flockswitch-image-20240229-123456.png");
    }
}
