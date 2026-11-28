//! User settings kept outside the database (L3): restoring a backup replaces the database
//! contents, and it must not change the folder the backups go to.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// File name of the settings inside the app config directory.
pub const SETTINGS_FILE: &str = "settings.json";

/// What the user chose. Every field is optional, so a file from an older or newer build
/// still loads.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub backup_folder: Option<PathBuf>,
}

impl Settings {
    /// Reads the settings. A missing file means nothing was chosen yet; an unreadable or
    /// corrupt one must not stop the app, so it is logged and treated as not set.
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|err| {
                eprintln!("contaman: ignoring corrupt settings file: {err}");
                Self::default()
            }),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(err) => {
                eprintln!("contaman: cannot read the settings file: {err}");
                Self::default()
            }
        }
    }

    /// Writes the settings through a temporary file and a rename, so a crash never leaves
    /// a half-written file behind.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, path).inspect_err(|_| {
            let _ = std::fs::remove_file(&temporary);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_path(dir: &tempfile::TempDir) -> PathBuf {
        dir.path().join("config").join(SETTINGS_FILE)
    }

    #[test]
    fn a_missing_file_means_no_folder_was_chosen() {
        let dir = tempfile::tempdir().unwrap();

        assert_eq!(Settings::load(&settings_path(&dir)), Settings::default());
    }

    #[test]
    fn a_saved_folder_is_read_back_and_no_temporary_file_remains() {
        let dir = tempfile::tempdir().unwrap();
        let path = settings_path(&dir);
        let settings = Settings {
            backup_folder: Some(PathBuf::from("/Volumes/disk/backups")),
        };

        settings.save(&path).unwrap();

        assert_eq!(Settings::load(&path), settings);
        let files: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(files, [SETTINGS_FILE]);
    }

    #[test]
    fn the_file_uses_the_camel_case_key_backup_folder() {
        let dir = tempfile::tempdir().unwrap();
        let path = settings_path(&dir);

        Settings {
            backup_folder: Some(PathBuf::from("/b")),
        }
        .save(&path)
        .unwrap();

        let text = std::fs::read_to_string(&path).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value, serde_json::json!({ "backupFolder": "/b" }));
    }

    #[test]
    fn saving_again_replaces_the_previous_folder() {
        let dir = tempfile::tempdir().unwrap();
        let path = settings_path(&dir);
        for folder in ["/one", "/two"] {
            Settings {
                backup_folder: Some(PathBuf::from(folder)),
            }
            .save(&path)
            .unwrap();
        }

        assert_eq!(
            Settings::load(&path).backup_folder,
            Some(PathBuf::from("/two"))
        );
    }

    #[test]
    fn a_corrupt_file_is_treated_as_not_set() {
        let dir = tempfile::tempdir().unwrap();
        let path = settings_path(&dir);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "{ not json").unwrap();

        assert_eq!(Settings::load(&path), Settings::default());
    }
}
