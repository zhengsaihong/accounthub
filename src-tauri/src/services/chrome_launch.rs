use std::path::Path;
use std::process::Command;

use crate::models::account::Account;
use crate::platforms::switch_profile;
use crate::services::launch_error::{LaunchError, SwitchOutcome};

pub fn launch(account: &Account, url: Option<&str>, ready: bool) -> Result<(), LaunchError> {
    if !ready {
        return Err(LaunchError::ChannelNotReady);
    }
    if url.is_some_and(|value| !is_supported_url(value)) {
        return Err(LaunchError::InvalidUrl);
    }
    let executable = account
        .channel
        .executable()
        .ok_or_else(|| LaunchError::ExecutableNotFound(account.channel.name().to_string()))?;
    if url.is_none() {
        match switch_profile(account) {
            SwitchOutcome::Switched => return Ok(()),
            SwitchOutcome::NotOpen => {}
            SwitchOutcome::Failed(error) => return Err(error),
        }
    }
    start_chrome(&executable, &account.profile_directory, url)
}

fn start_chrome(
    executable: &Path,
    profile_directory: &str,
    url: Option<&str>,
) -> Result<(), LaunchError> {
    let mut command = Command::new(executable);
    command.arg(format!("--profile-directory={profile_directory}"));
    if let Some(url) = url {
        command.arg(url);
    } else {
        command.args(["--new-window", "chrome://newtab/"]);
    }
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| LaunchError::ProcessStartFailed(error.to_string()))
}

fn is_supported_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    (lower.starts_with("https://") || lower.starts_with("http://"))
        && !url.contains('\0')
        && !url.chars().any(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::is_supported_url;

    #[test]
    fn accepts_web_urls_only() {
        assert!(is_supported_url("https://myaccount.google.com/"));
        assert!(is_supported_url("http://localhost:3000"));
        assert!(!is_supported_url("chrome://settings"));
        assert!(!is_supported_url("--user-data-dir=/tmp/chrome"));
        assert!(!is_supported_url("https://example.com/a b"));
    }
}
