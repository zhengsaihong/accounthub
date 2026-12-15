#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use crate::models::account::Account;
use crate::models::chrome_channel::ChromeChannel;
use crate::services::launch_error::SwitchOutcome;

pub fn accessibility_required() -> bool {
    cfg!(target_os = "macos")
}

pub fn has_accessibility_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        macos::has_accessibility_permission()
    }
    #[cfg(target_os = "windows")]
    {
        return true;
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        false
    }
}

pub fn open_accessibility_settings() {
    #[cfg(target_os = "macos")]
    macos::open_accessibility_settings();
}

pub fn open_file_settings() {
    #[cfg(target_os = "macos")]
    macos::open_file_settings();
}

pub fn switch_profile(account: &Account) -> SwitchOutcome {
    #[cfg(target_os = "macos")]
    {
        macos::switch_profile(account)
    }
    #[cfg(target_os = "windows")]
    {
        return windows::switch_profile(account);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = account;
        SwitchOutcome::NotOpen
    }
}

pub fn open_account_ids(channel: ChromeChannel, accounts: &[Account]) -> Option<Vec<String>> {
    #[cfg(target_os = "macos")]
    {
        macos::open_account_ids(channel, accounts)
    }
    #[cfg(target_os = "windows")]
    {
        return windows::open_account_ids(channel, accounts);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = (channel, accounts);
        Some(Vec::new())
    }
}
