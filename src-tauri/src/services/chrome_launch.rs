use std::process::Command;

use log::{error, info};
use serde::{Deserialize, Serialize};

use crate::models::{Account, ChromeChannel};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LaunchError {
    ExecutableNotFound(String),
    ProcessStartFailed(String),
    ProfileNotFound,
    AccessibilityDisabled,
    SwitchFailed(String),
}

impl std::fmt::Display for LaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LaunchError::ExecutableNotFound(name) => {
                write!(f, "{} not found. Is it installed?", name)
            }
            LaunchError::ProcessStartFailed(reason) => {
                write!(f, "Failed to start Chrome: {}", reason)
            }
            LaunchError::ProfileNotFound => write!(f, "Profile not found"),
            LaunchError::AccessibilityDisabled => {
                write!(f, "Accessibility access required. Enable in System Settings.")
            }
            LaunchError::SwitchFailed(reason) => {
                write!(f, "Failed to switch profile: {}", reason)
            }
        }
    }
}

pub struct ChromeLaunchService;

impl ChromeLaunchService {
    /// Launch or switch to a Chrome account
    pub fn launch(account: &Account, url: Option<&str>) -> Result<(), LaunchError> {
        let channel = &account.channel;

        // Check if Chrome is running for this channel
        if Self::is_chrome_running(channel) {
            info!("Chrome ({}) is running, attempting profile switch", channel.name());
            // Try platform-specific profile switch
            match Self::switch_profile(account) {
                Ok(()) => {
                    if let Some(url) = url {
                        // Open URL in the switched profile
                        Self::open_url_in_profile(account, url)?;
                    }
                    return Ok(());
                }
                Err(e) => {
                    info!("Profile switch failed ({}), launching new instance", e);
                    // Fall through to launch new instance
                }
            }
        }

        // Launch new Chrome instance with specific profile
        Self::launch_new_instance(account, url)
    }

    fn launch_new_instance(account: &Account, url: Option<&str>) -> Result<(), LaunchError> {
        let exe = account
            .channel
            .executable_path()
            .ok_or_else(|| LaunchError::ExecutableNotFound(account.channel.name().to_string()))?;

        let mut cmd = Command::new(&exe);
        cmd.arg(format!(
            "--profile-directory={}",
            account.profile_directory
        ));

        if let Some(url) = url {
            cmd.arg(url);
        }

        match cmd.spawn() {
            Ok(_) => {
                info!(
                    "Launched {} with profile {}",
                    account.channel.name(),
                    account.profile_directory
                );
                Ok(())
            }
            Err(e) => {
                error!("Failed to launch Chrome: {}", e);
                Err(LaunchError::ProcessStartFailed(e.to_string()))
            }
        }
    }

    fn open_url_in_profile(account: &Account, url: &str) -> Result<(), LaunchError> {
        let exe = account
            .channel
            .executable_path()
            .ok_or_else(|| LaunchError::ExecutableNotFound(account.channel.name().to_string()))?;

        Command::new(&exe)
            .arg(format!(
                "--profile-directory={}",
                account.profile_directory
            ))
            .arg(url)
            .spawn()
            .map_err(|e| LaunchError::ProcessStartFailed(e.to_string()))?;

        Ok(())
    }

    /// Check if Chrome is running for a given channel
    pub fn is_chrome_running(channel: &ChromeChannel) -> bool {
        #[cfg(target_os = "macos")]
        {
            crate::platforms::macos::is_chrome_running(channel)
        }

        #[cfg(target_os = "windows")]
        {
            crate::platforms::windows::is_chrome_running(channel)
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            false
        }
    }

    /// Switch Chrome to a specific profile using platform-specific APIs
    fn switch_profile(account: &Account) -> Result<(), LaunchError> {
        #[cfg(target_os = "macos")]
        {
            crate::platforms::macos::switch_chrome_profile(account)
        }

        #[cfg(target_os = "windows")]
        {
            crate::platforms::windows::switch_chrome_profile(account)
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            Err(LaunchError::SwitchFailed("Platform not supported".to_string()))
        }
    }

    /// Detect which accounts have open Chrome windows
    pub fn detect_open_windows(channel: &ChromeChannel) -> Vec<String> {
        #[cfg(target_os = "macos")]
        {
            crate::platforms::macos::detect_open_windows(channel)
        }

        #[cfg(target_os = "windows")]
        {
            crate::platforms::windows::detect_open_windows(channel)
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            vec![]
        }
    }
}
