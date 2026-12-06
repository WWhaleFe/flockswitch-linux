//! Desktop folder selection through the XDG FileChooser portal.

use ashpd::desktop::file_chooser::SelectedFiles;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};

pub fn pick_folder(start: Option<PathBuf>, title: String) -> Receiver<Option<PathBuf>> {
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new().name("folder-chooser".into()).spawn(move || {
        let result = async_io::block_on(async {
            let request = || SelectedFiles::open_file().title(title.as_str()).directory(true).modal(true);
            let request = match start.filter(|dir| dir.is_dir()) {
                Some(dir) => request().current_folder(dir).unwrap_or_else(|_| request()),
                None => request(),
            };
            let selected = request.send().await?.response()?;
            Ok::<_, ashpd::Error>(selected.uris().first().and_then(|uri| file_uri_path(uri.as_str())))
        });
        let dir = match result {
            Ok(dir) => dir,
            Err(e) => {
                log::warn!("Folder chooser: {e}");
                None
            }
        };
        let _ = tx.send(dir);
    });
    if let Err(e) = spawned {
        log::warn!("Could not start folder chooser: {e}");
    }
    rx
}

fn file_uri_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let path = rest.strip_prefix("localhost").filter(|path| path.starts_with('/')).unwrap_or(rest);
    if !path.starts_with('/') || path.contains(['?', '#']) { return None; }
    let mut bytes = path.bytes();
    let mut decoded = Vec::with_capacity(path.len());
    while let Some(byte) = bytes.next() {
        decoded.push(if byte == b'%' {
            let high = (bytes.next()? as char).to_digit(16)?;
            let low = (bytes.next()? as char).to_digit(16)?;
            (high * 16 + low) as u8
        } else { byte });
    }
    if decoded.contains(&0) { return None; }
    Some(std::ffi::OsString::from_vec(decoded).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_file_uris_preserve_path_bytes() {
        assert_eq!(file_uri_path("file:///tmp/%ED%8F%B4%EB%8D%94%20%23%25+"), Some(PathBuf::from("/tmp/폴더 #%+")));
        assert_eq!(file_uri_path("file://localhost/tmp/folder"), Some(PathBuf::from("/tmp/folder")));
        assert_eq!(file_uri_path("file:///tmp/%FF"), Some(std::ffi::OsString::from_vec(b"/tmp/\xff".to_vec()).into()));
    }

    #[test]
    fn nonlocal_or_invalid_uris_are_ignored() {
        for uri in ["https://example.com/folder", "file://server/tmp/folder", "file:///tmp/%", "file:///tmp/%GG", "file:///tmp/%00", "file:///tmp/folder#fragment"] {
            assert_eq!(file_uri_path(uri), None, "{uri}");
        }
    }
}
