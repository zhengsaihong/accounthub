use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use log::{debug, error, info, warn};

use crate::models::account::{Account, ChromeLocalState};
use crate::models::chrome_channel::ChromeChannel;

/// Result of a full scan across all Chrome channels
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub accounts: Vec<Account>,
    pub ready_channels: Vec<ChromeChannel>,
    pub failed_channels: Vec<ChromeChannel>,
    pub blocked_channels: Vec<ChromeChannel>,
}

pub struct AccountScanService;

impl AccountScanService {
    /// Scan all Chrome channels and return accounts
    pub fn scan() -> ScanResult {
        let mut result = ScanResult::default();

        for channel in ChromeChannel::all_cases() {
            match Self::scan_channel(&channel) {
                Ok(accounts) => {
                    info!("Scanned {}: {} accounts", channel.name(), accounts.len());
                    result.accounts.extend(accounts);
                    result.ready_channels.push(channel);
                }
                Err(e) => {
                    let err_str = e.to_string();
                    warn!("Failed to scan {}: {}", channel.name(), err_str);

                    if err_str.contains("No such file") || err_str.contains("not found") {
                        // Channel not installed — not an error
                        debug!("{} not installed, skipping", channel.name());
                    } else {
                        result.failed_channels.push(channel.clone());
                        if err_str.contains("Permission denied") || err_str.contains("Access is denied") {
                            result.blocked_channels.push(channel);
                        }
                    }
                }
            }
        }

        // Cache results
        if let Err(e) = Self::cache_accounts(&result.accounts) {
            warn!("Failed to cache accounts: {}", e);
        }

        result
    }

    /// Load cached accounts without scanning
    pub fn load_cached() -> Vec<Account> {
        match Self::cache_path() {
            Some(path) if path.exists() => {
                match fs::read(&path) {
                    Ok(data) => serde_json::from_slice(&data).unwrap_or_default(),
                    Err(e) => {
                        warn!("Failed to read cache: {}", e);
                        vec![]
                    }
                }
            }
            _ => vec![],
        }
    }

    fn scan_channel(channel: &ChromeChannel) -> Result<Vec<Account>, Box<dyn std::error::Error>> {
        let data_dir = channel
            .data_directory()
            .ok_or("Chrome data directory not found")?;

        let local_state_path = channel
            .local_state_path()
            .ok_or("Local State path not found")?;

        if !local_state_path.exists() {
            return Err(format!("No such file: {:?}", local_state_path).into());
        }

        let data = fs::read_to_string(&local_state_path)?;
        let local_state: ChromeLocalState = serde_json::from_str(&data)?;

        let info_cache = local_state
            .profile
            .and_then(|p| p.info_cache)
            .unwrap_or_default();

        let mut accounts = Vec::new();

        for (dir_name, profile_info) in &info_cache {
            if !Self::is_valid_profile_directory(dir_name) {
                continue;
            }

            let profile_dir = data_dir.join(dir_name);
            if !profile_dir.exists() {
                continue;
            }

            let display_name = profile_info
                .gaia_given_name
                .as_deref()
                .or(profile_info.name.as_deref())
                .unwrap_or("Unknown")
                .to_string();

            let local_name = profile_info.name.clone().unwrap_or_default();
            let email = profile_info.user_name.clone();

            // Try to load avatar image
            let avatar_data = Self::load_avatar(&profile_dir);

            let account = Account::new(
                dir_name.clone(),
                channel.clone(),
                display_name,
                email,
                avatar_data,
                local_name,
            );

            accounts.push(account);
        }

        // Sort by profile directory (Default first, then Profile 1, 2, etc.)
        accounts.sort_by(|a, b| {
            if a.profile_directory == "Default" {
                return std::cmp::Ordering::Less;
            }
            if b.profile_directory == "Default" {
                return std::cmp::Ordering::Greater;
            }
            a.profile_directory.cmp(&b.profile_directory)
        });

        Ok(accounts)
    }

    fn is_valid_profile_directory(name: &str) -> bool {
        if name == "Default" {
            return true;
        }
        // Match "Profile N" where N is a number
        if let Some(suffix) = name.strip_prefix("Profile ") {
            return suffix.chars().all(|c| c.is_ascii_digit()) && !suffix.is_empty();
        }
        false
    }

    fn load_avatar(profile_dir: &PathBuf) -> Option<String> {
        // Try JPEG first (most common), then PNG
        let candidates = ["Google Profile Picture.jpg", "Google Profile.png"];
        for name in &candidates {
            let path = profile_dir.join(name);
            if path.exists() {
                if let Ok(data) = fs::read(&path) {
                    return Some(BASE64.encode(&data));
                }
            }
        }
        None
    }

    fn cache_path() -> Option<PathBuf> {
        dirs::cache_dir().map(|d| d.join("accounthub").join("accounts.json"))
    }

    fn cache_accounts(accounts: &[Account]) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(path) = Self::cache_path() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let data = serde_json::to_vec_pretty(accounts)?;
            fs::write(path, data)?;
        }
        Ok(())
    }

    /// Get the scan results structure combining fresh scan with cached data
    pub fn scan_or_load_cached(force_scan: bool) -> ScanResult {
        if force_scan {
            Self::scan()
        } else {
            let cached = Self::load_cached();
            if cached.is_empty() {
                Self::scan()
            } else {
                ScanResult {
                    accounts: cached,
                    ready_channels: ChromeChannel::all_cases(),
                    failed_channels: vec![],
                    blocked_channels: vec![],
                }
            }
        }
    }
}
