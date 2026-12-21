use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChromeChannel {
    Stable,
    Beta,
    Dev,
    Canary,
}

impl ChromeChannel {
    pub fn all() -> [ChromeChannel; 4] {
        [Self::Stable, Self::Beta, Self::Dev, Self::Canary]
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
            Self::Dev => "dev",
            Self::Canary => "canary",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "stable" => Some(Self::Stable),
            "beta" => Some(Self::Beta),
            "dev" => Some(Self::Dev),
            "canary" => Some(Self::Canary),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Stable => "Chrome",
            Self::Beta => "Chrome Beta",
            Self::Dev => "Chrome Dev",
            Self::Canary => "Chrome Canary",
        }
    }

    pub fn folder_name(self) -> &'static str {
        match self {
            Self::Stable => "Chrome",
            Self::Beta => "Chrome Beta",
            Self::Dev => "Chrome Dev",
            #[cfg(target_os = "windows")]
            Self::Canary => "Chrome SxS",
            #[cfg(not(target_os = "windows"))]
            Self::Canary => "Chrome Canary",
        }
    }

    #[cfg(target_os = "macos")]
    pub fn bundle_id(self) -> &'static str {
        match self {
            Self::Stable => "com.google.Chrome",
            Self::Beta => "com.google.Chrome.beta",
            Self::Dev => "com.google.Chrome.dev",
            Self::Canary => "com.google.Chrome.canary",
        }
    }

    pub fn google_root() -> Option<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            Some(dirs::home_dir()?.join("Library/Application Support/Google"))
        }
        #[cfg(target_os = "windows")]
        {
            Some(dirs::data_local_dir()?.join("Google"))
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            None
        }
    }

    pub fn data_directory_under(self, google_root: &Path) -> PathBuf {
        let folder = google_root.join(self.folder_name());
        #[cfg(target_os = "windows")]
        {
            folder.join("User Data")
        }
        #[cfg(not(target_os = "windows"))]
        {
            folder
        }
    }

    pub fn data_directory(self) -> Option<PathBuf> {
        Some(self.data_directory_under(&Self::google_root()?))
    }

    pub fn executable(self) -> Option<PathBuf> {
        self.executable_candidates()
            .into_iter()
            .find(|path| path.is_file())
    }

    pub fn executable_candidates(self) -> Vec<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            let bundle = match self {
                Self::Stable => "Google Chrome.app",
                Self::Beta => "Google Chrome Beta.app",
                Self::Dev => "Google Chrome Dev.app",
                Self::Canary => "Google Chrome Canary.app",
            };
            let binary = bundle.trim_end_matches(".app");
            let mut paths = vec![
                PathBuf::from("/Applications")
                    .join(bundle)
                    .join("Contents/MacOS")
                    .join(binary),
            ];
            if let Some(home) = dirs::home_dir() {
                paths.push(
                    home.join("Applications")
                        .join(bundle)
                        .join("Contents/MacOS")
                        .join(binary),
                );
            }
            paths
        }
        #[cfg(target_os = "windows")]
        {
            let mut roots = Vec::new();
            if let Some(local) = dirs::data_local_dir() {
                roots.push(local);
            }
            if let Ok(program) = std::env::var("PROGRAMFILES") {
                roots.push(PathBuf::from(program));
            }
            if let Ok(program) = std::env::var("PROGRAMFILES(X86)") {
                roots.push(PathBuf::from(program));
            }
            roots
                .into_iter()
                .map(|root| match self {
                    Self::Canary => root
                        .join("Google")
                        .join("Chrome SxS")
                        .join("Application")
                        .join("chrome.exe"),
                    _ => root
                        .join("Google")
                        .join(self.folder_name())
                        .join("Application")
                        .join("chrome.exe"),
                })
                .collect()
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            Vec::new()
        }
    }
}

impl Serialize for ChromeChannel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}

impl<'de> Deserialize<'de> for ChromeChannel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let id = String::deserialize(deserializer)?;
        ChromeChannel::from_id(&id)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown channel {id}")))
    }
}

fn canonical(path: &Path) -> PathBuf {
    let normalized = normalize(path);
    std::fs::canonicalize(&normalized).unwrap_or(normalized)
}

pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub fn paths_equal(left: &Path, right: &Path) -> bool {
    let left = canonical(left);
    let right = canonical(right);
    #[cfg(windows)]
    {
        left.to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}

pub fn is_valid_chrome_folder(path: &Path) -> bool {
    let Some(root) = ChromeChannel::google_root() else {
        return false;
    };
    if paths_equal(path, &root) {
        return true;
    }
    ChromeChannel::all().iter().any(|channel| {
        channel
            .data_directory()
            .is_some_and(|directory| paths_equal(path, &directory))
    })
}

pub fn resolve_data_directory(channel: ChromeChannel, selected: Option<&Path>) -> Option<PathBuf> {
    let default = channel.data_directory()?;
    let Some(selected) = selected else {
        return Some(default);
    };
    let Some(root) = ChromeChannel::google_root() else {
        return Some(default);
    };
    if paths_equal(selected, &root) {
        return Some(channel.data_directory_under(selected));
    }
    if paths_equal(selected, &default) {
        return Some(selected.to_path_buf());
    }
    Some(default)
}
