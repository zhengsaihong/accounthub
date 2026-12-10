/// Windows-specific platform implementations
use log::{debug, error, info};
use std::process::Command;

use crate::models::{Account, ChromeChannel};
use crate::services::chrome_launch::LaunchError;

/// Check if Chrome is running by scanning processes
pub fn is_chrome_running(_channel: &ChromeChannel) -> bool {
    let output = Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq chrome.exe", "/NH"])
        .output();

    match output {
        Ok(o) => {
            let out = String::from_utf8_lossy(&o.stdout);
            out.contains("chrome.exe")
        }
        Err(_) => false,
    }
}

/// Switch Chrome to a specific profile
/// Windows approach: launch Chrome with --profile-directory flag
/// Chrome on Windows handles multiple instances gracefully
pub fn switch_chrome_profile(account: &Account) -> Result<(), LaunchError> {
    let exe = account
        .channel
        .executable_path()
        .ok_or_else(|| LaunchError::ExecutableNotFound(account.channel.name().to_string()))?;

    info!("Opening Chrome profile {} on Windows", account.profile_directory);

    let result = Command::new(&exe)
        .arg(format!("--profile-directory={}", account.profile_directory))
        .spawn();

    match result {
        Ok(_) => Ok(()),
        Err(e) => Err(LaunchError::SwitchFailed(e.to_string())),
    }
}

/// Detect open Chrome windows on Windows
/// Uses wmic to get window titles
pub fn detect_open_windows(channel: &ChromeChannel) -> Vec<String> {
    let output = Command::new("wmic")
        .args(["process", "where", "name='chrome.exe'", "get", "CommandLine"])
        .output();

    match output {
        Ok(o) if o.status.success() => {
            let out = String::from_utf8_lossy(&o.stdout);
            debug!("Chrome processes: {}", out);
            // Parse profile directories from command line args
            out.lines()
                .filter_map(|line| {
                    if line.contains("--profile-directory=") {
                        let start = line.find("--profile-directory=")? + "--profile-directory=".len();
                        let end = line[start..].find(' ').map(|i| start + i).unwrap_or(line.len());
                        Some(line[start..end].trim_matches('"').to_string())
                    } else {
                        None
                    }
                })
                .collect()
        }
        _ => vec![],
    }
}

/// Check if Windows Accessibility (UI Automation) is available
/// On Windows, most apps have this by default without explicit permissions
pub fn has_accessibility_permission() -> bool {
    true // Windows doesn't require explicit accessibility permissions
}

/// Open Windows Settings for accessibility
pub fn open_accessibility_settings() {
    let _ = Command::new("ms-settings:easeofaccess")
        .spawn()
        .or_else(|_| Command::new("control").arg("access.cpl").spawn());
}
