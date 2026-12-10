use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Chrome release channel
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ChromeChannel {
    Stable,
    Beta,
    Dev,
    Canary,
}

impl ChromeChannel {
    pub fn all_cases() -> Vec<ChromeChannel> {
        vec![
            ChromeChannel::Stable,
            ChromeChannel::Beta,
            ChromeChannel::Dev,
            ChromeChannel::Canary,
        ]
    }

    pub fn id(&self) -> &str {
        match self {
            ChromeChannel::Stable => "stable",
            ChromeChannel::Beta => "beta",
            ChromeChannel::Dev => "dev",
            ChromeChannel::Canary => "canary",
        }
    }

    pub fn name(&self) -> &str {
        match self {
            ChromeChannel::Stable => "Chrome",
            ChromeChannel::Beta => "Chrome Beta",
            ChromeChannel::Dev => "Chrome Dev",
            ChromeChannel::Canary => "Chrome Canary",
        }
    }

    /// Bundle ID for macOS
    #[cfg(target_os = "macos")]
    pub fn bundle_id(&self) -> &str {
        match self {
            ChromeChannel::Stable => "com.google.Chrome",
            ChromeChannel::Beta => "com.google.Chrome.beta",
            ChromeChannel::Dev => "com.google.Chrome.dev",
            ChromeChannel::Canary => "com.google.Chrome.canary",
        }
    }

    /// Process name for Windows
    #[cfg(target_os = "windows")]
    pub fn process_name(&self) -> &str {
        "chrome.exe"
    }

    /// Directory where Chrome stores user data for this channel
    pub fn data_directory(&self) -> Option<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            let home = dirs::home_dir()?;
            let base = home.join("Library/Application Support/Google");
            let dir = match self {
                ChromeChannel::Stable => base.join("Chrome"),
                ChromeChannel::Beta => base.join("Chrome Beta"),
                ChromeChannel::Dev => base.join("Chrome Dev"),
                ChromeChannel::Canary => base.join("Chrome Canary"),
            };
            Some(dir)
        }

        #[cfg(target_os = "windows")]
        {
            let appdata = dirs::data_dir()?;
            let base = appdata.join("Google");
            let dir = match self {
                ChromeChannel::Stable => base.join("Chrome").join("User Data"),
                ChromeChannel::Beta => base.join("Chrome Beta").join("User Data"),
                ChromeChannel::Dev => base.join("Chrome Dev").join("User Data"),
                ChromeChannel::Canary => base.join("Chrome SxS").join("User Data"),
            };
            Some(dir)
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            None
        }
    }

    /// Path to the Local State JSON file
    pub fn local_state_path(&self) -> Option<PathBuf> {
        self.data_directory().map(|d| d.join("Local State"))
    }

    /// Path to the Chrome executable
    pub fn executable_path(&self) -> Option<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            let app_name = match self {
                ChromeChannel::Stable => "Google Chrome.app",
                ChromeChannel::Beta => "Google Chrome Beta.app",
                ChromeChannel::Dev => "Google Chrome Dev.app",
                ChromeChannel::Canary => "Google Chrome Canary.app",
            };
            let exe_name = match self {
                ChromeChannel::Stable => "Google Chrome",
                ChromeChannel::Beta => "Google Chrome Beta",
                ChromeChannel::Dev => "Google Chrome Dev",
                ChromeChannel::Canary => "Google Chrome Canary",
            };
            let path = PathBuf::from("/Applications")
                .join(app_name)
                .join("Contents/MacOS")
                .join(exe_name);
            if path.exists() {
                Some(path)
            } else {
                None
            }
        }

        #[cfg(target_os = "windows")]
        {
            let program_files = PathBuf::from(
                std::env::var("PROGRAMFILES").unwrap_or_else(|_| "C:\\Program Files".to_string()),
            );
            let path = match self {
                ChromeChannel::Stable => program_files
                    .join("Google")
                    .join("Chrome")
                    .join("Application")
                    .join("chrome.exe"),
                ChromeChannel::Beta => program_files
                    .join("Google")
                    .join("Chrome Beta")
                    .join("Application")
                    .join("chrome.exe"),
                ChromeChannel::Dev => program_files
                    .join("Google")
                    .join("Chrome Dev")
                    .join("Application")
                    .join("chrome.exe"),
                ChromeChannel::Canary => dirs::data_dir()
                    .unwrap_or_default()
                    .join("Google")
                    .join("Chrome SxS")
                    .join("Application")
                    .join("chrome.exe"),
            };
            if path.exists() {
                Some(path)
            } else {
                None
            }
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            None
        }
    }
}
