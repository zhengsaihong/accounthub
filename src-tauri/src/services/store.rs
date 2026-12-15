use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default)]
    pub chrome_folder: Option<PathBuf>,
    #[serde(default)]
    pub chrome_bookmark: Option<Vec<u8>>,
    #[serde(default)]
    pub setup_complete: bool,
    #[serde(default = "default_sort_preference")]
    pub sort_preference: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            chrome_folder: None,
            chrome_bookmark: None,
            setup_complete: false,
            sort_preference: default_sort_preference(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let Some(path) = app_file("config.json") else {
            return Self::default();
        };
        let mut config = fs::read(&path)
            .ok()
            .and_then(|data| serde_json::from_slice::<Config>(&data).ok())
            .unwrap_or_default();
        if !valid_sort_preference(&config.sort_preference) {
            config.sort_preference = default_sort_preference();
        }
        if let Some(folder) = &config.chrome_folder
            && !crate::models::chrome_channel::is_valid_chrome_folder(folder)
        {
            return Config {
                chrome_folder: None,
                chrome_bookmark: None,
                setup_complete: config.setup_complete,
                sort_preference: config.sort_preference,
            };
        }
        config
    }

    pub fn update(&mut self, change: impl FnOnce(&mut Self)) -> Result<(), String> {
        let mut next = self.clone();
        change(&mut next);
        save_json("config.json", &next)?;
        *self = next;
        Ok(())
    }
}

fn default_sort_preference() -> String {
    "email".into()
}

pub fn valid_sort_preference(value: &str) -> bool {
    matches!(value, "email" | "frequency" | "recent")
}

pub fn app_dir() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("AccountHub"))
}

pub fn app_file(name: &str) -> Option<PathBuf> {
    Some(app_dir()?.join(name))
}

pub fn save_json(name: &str, value: &(impl Serialize + ?Sized)) -> Result<(), String> {
    let path = app_file(name).ok_or("save-failed")?;
    let data = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    atomic_write(&path, &data).map_err(|error| {
        log::warn!("failed to save {name}: {error}");
        "save-failed".to_string()
    })
}

fn atomic_write(path: &Path, data: &[u8]) -> io::Result<()> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("missing parent directory"))?;
    fs::create_dir_all(parent)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
        options.mode(0o600);
    }
    let nonce = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
    let temp = parent.join(format!(".accounthub.{}.{nonce}.tmp", std::process::id()));
    let mut file = options.open(&temp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn validates_sort_preferences() {
        assert!(valid_sort_preference("email"));
        assert!(valid_sort_preference("frequency"));
        assert!(valid_sort_preference("recent"));
        assert!(!valid_sort_preference("unknown"));
    }

    #[test]
    fn atomic_write_replaces_existing_file() {
        let root = std::env::temp_dir().join(format!(
            "accounthub-store-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let path = root.join("data.json");
        fs::write(&path, b"old").unwrap();

        atomic_write(&path, b"new").unwrap();

        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn failed_replace_leaves_destination_intact_and_removes_temp() {
        let root = std::env::temp_dir().join(format!("accounthub-failed-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("data.json");
        fs::create_dir(&path).unwrap();
        fs::write(path.join("original"), b"old").unwrap();
        assert!(atomic_write(&path, b"new").is_err());
        assert_eq!(fs::read(path.join("original")).unwrap(), b"old");
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }
}
