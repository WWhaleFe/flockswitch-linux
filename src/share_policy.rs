//! Local administrator permission, kept outside user settings and master snapshots.
use anyhow::{ensure, Context, Result};
use flock_net::SharePolicy;
use serde::Deserialize;
use std::os::unix::fs::MetadataExt;

const FOLDER: &str = "/etc/flockswitch";
const FILE: &str = "/etc/flockswitch/policy.toml";

pub fn trusted(uid: u32, mode: u32) -> bool {
    uid == 0 && mode & 0o022 == 0
}

pub fn parse(text: &str) -> SharePolicy {
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Policy { text: bool, files: bool, images: bool }
    toml::from_str::<Policy>(text)
        .map(|p| SharePolicy { text: p.text, files: p.files, images: p.images })
        .unwrap_or_default()
}

pub fn read() -> SharePolicy {
    let read_trusted = || -> Option<SharePolicy> {
        let folder = std::fs::symlink_metadata(FOLDER).ok()?;
        if !folder.is_dir() || !trusted(folder.uid(), folder.mode()) { return None; }
        let path_metadata = std::fs::symlink_metadata(FILE).ok()?;
        if !path_metadata.is_file() || !trusted(path_metadata.uid(), path_metadata.mode()) { return None; }
        let mut file = std::fs::File::open(FILE).ok()?;
        let metadata = file.metadata().ok()?;
        if !metadata.is_file() || !trusted(metadata.uid(), metadata.mode()) { return None; }
        use std::io::Read;
        let mut text = String::new();
        file.read_to_string(&mut text).ok()?;
        Some(parse(&text))
    };
    read_trusted().unwrap_or_default()
}

/// Blocking: call from a background thread and re-read the policy afterwards.
pub fn request(policy: SharePolicy) -> Result<()> {
    // Only fixed paths and boolean literals enter the shell script.
    let script = format!(
        "set -eu\nmkdir -p '{FOLDER}'\n\
         test ! -L '{FOLDER}'\n\
         chown root:root '{FOLDER}'\nchmod 755 '{FOLDER}'\n\
         temporary=$(mktemp '{FOLDER}/policy.XXXXXX')\n\
         trap 'rm -f \"$temporary\"' EXIT\n\
         printf 'text = {}\\nfiles = {}\\nimages = {}\\n' > \"$temporary\"\n\
         chown root:root \"$temporary\"\nchmod 644 \"$temporary\"\n\
         mv -f \"$temporary\" '{FILE}'",
        policy.text, policy.files, policy.images,
    );
    log::info!("{}", crate::i18n::texts().clip_admin_prompt);
    let status = std::process::Command::new("pkexec")
        .args(["/bin/sh", "-c", &script]).status().with_context(|| {
            format!("cannot request administrator permission; if pkexec is missing, an administrator can run:\nsudo /bin/sh -c '{}'", script.replace('\'', "'\"'\"'"))
        })?;
    ensure!(status.success(), "administrator permission was cancelled or failed");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_keys_are_denied_and_invalid_policy_is_denied() {
        assert_eq!(parse(""), SharePolicy::default());
        assert_eq!(parse("text = true"), SharePolicy { text: true, images: false, files: false });
        assert_eq!(parse("text = true\nimages = true\nfiles = true"), SharePolicy { text: true, images: true, files: true });
        assert_eq!(parse("files = true"), SharePolicy { text: false, files: true, images: false });
        assert_eq!(parse("images = true"), SharePolicy { text: false, files: false, images: true });
        assert_eq!(parse("files = true\nimages = true"), SharePolicy { text: false, files: true, images: true });
        for text in ["files = true\nimages = 'yes'", "files =", "files = 1", "files = false\nimages = false"] {
            assert_eq!(parse(text), SharePolicy::default());
        }
    }

    #[test]
    fn only_root_without_group_or_world_write_is_trusted() {
        for mode in [0o644, 0o755, 0o100644, 0o40755, 0o600] { assert!(trusted(0, mode)); }
        for mode in [0o664, 0o666, 0o775, 0o777, 0o757] { assert!(!trusted(0, mode)); }
        for uid in [1, 501, u32::MAX] { assert!(!trusted(uid, 0o644)); }
    }
}
