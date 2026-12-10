/// macOS-specific platform implementations
use log::{debug, error, info, warn};
use std::process::Command;

use crate::models::{Account, ChromeChannel};
use crate::services::chrome_launch::LaunchError;

/// Check if Chrome is running for a given channel using `ps` command
pub fn is_chrome_running(channel: &ChromeChannel) -> bool {
    let bundle_id = channel.bundle_id();
    let output = Command::new("pgrep")
        .arg("-f")
        .arg(bundle_id)
        .output();

    match output {
        Ok(o) => !o.stdout.is_empty(),
        Err(_) => false,
    }
}

/// Get PIDs of running Chrome processes for a channel
pub fn chrome_pids(channel: &ChromeChannel) -> Vec<u32> {
    let bundle_id = channel.bundle_id();
    let output = Command::new("pgrep")
        .arg("-f")
        .arg(bundle_id)
        .output();

    match output {
        Ok(o) => {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter_map(|l| l.trim().parse::<u32>().ok())
                .collect()
        }
        Err(_) => vec![],
    }
}

/// Switch Chrome to a specific profile using macOS Accessibility APIs
/// Falls back to launching a new window if switching fails
pub fn switch_chrome_profile(account: &Account) -> Result<(), LaunchError> {
    // Activate Chrome first
    let activate_script = format!(
        r#"
        tell application "{}" to activate
        "#,
        account.channel.name()
    );

    let result = Command::new("osascript")
        .arg("-e")
        .arg(&activate_script)
        .output();

    match result {
        Ok(o) if o.status.success() => {
            debug!("Activated {}", account.channel.name());
        }
        Ok(o) => {
            warn!(
                "Failed to activate Chrome: {}",
                String::from_utf8_lossy(&o.stderr)
            );
            return Err(LaunchError::SwitchFailed("Could not activate Chrome".to_string()));
        }
        Err(e) => {
            return Err(LaunchError::SwitchFailed(e.to_string()));
        }
    }

    // Use AppleScript to open a new window with the specific profile
    // Chrome supports --profile-directory flag when already running
    let profile_dir = &account.profile_directory;
    let exe_path = account.channel.executable_path()
        .ok_or_else(|| LaunchError::ExecutableNotFound(account.channel.name().to_string()))?;

    // Open new window via CLI since Chrome is already running
    let result = Command::new(exe_path)
        .arg(format!("--profile-directory={}", profile_dir))
        .spawn();

    match result {
        Ok(_) => {
            info!("Opened new window for profile {}", profile_dir);
            Ok(())
        }
        Err(e) => Err(LaunchError::SwitchFailed(e.to_string())),
    }
}

/// Detect which Chrome profiles have open windows using Accessibility APIs via AppleScript
pub fn detect_open_windows(channel: &ChromeChannel) -> Vec<String> {
    let script = format!(
        r#"
        tell application "System Events"
            tell process "{}"
                set windowTitles to name of every window
                return windowTitles as string
            end tell
        end tell
        "#,
        channel.name()
    );

    let output = Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output();

    match output {
        Ok(o) if o.status.success() => {
            let titles = String::from_utf8_lossy(&o.stdout);
            debug!("Chrome window titles: {}", titles);
            // We get window title strings — parse profile names from titles
            // Chrome window titles end with " - {profile name}"
            titles
                .split(',')
                .filter_map(|t| {
                    let t = t.trim();
                    // Chrome window titles may contain profile indicators
                    if t.is_empty() { None } else { Some(t.to_string()) }
                })
                .collect()
        }
        Ok(o) => {
            debug!(
                "No windows detected: {}",
                String::from_utf8_lossy(&o.stderr)
            );
            vec![]
        }
        Err(e) => {
            error!("Failed to detect Chrome windows: {}", e);
            vec![]
        }
    }
}

/// Check if macOS Accessibility permission is granted
pub fn has_accessibility_permission() -> bool {
    let output = Command::new("osascript")
        .arg("-e")
        .arg("tell application \"System Events\" to get name of first process")
        .output();

    match output {
        Ok(o) => o.status.success(),
        Err(_) => false,
    }
}

/// Open macOS System Settings to Accessibility pane
pub fn open_accessibility_settings() {
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn();
}
