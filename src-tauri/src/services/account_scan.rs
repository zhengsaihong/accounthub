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
    /// Error messages per channel for debugging
    pub errors: Vec<String>,
}

pub struct AccountScanService;

impl AccountScanService {
    /// Scan all Chrome channels and return accounts
    pub fn scan() -> ScanResult {
        let mut result = ScanResult::default();

        for channel in ChromeChannel::all_cases() {
            match Self::scan_channel(&channel) {
                Ok(Some(accounts)) => {
                    info!("Scanned {}: {} accounts", channel.name(), accounts.len());
                    result.accounts.extend(accounts);
                    result.ready_channels.push(channel);
                }
                Ok(None) => {
                    // Not installed — silently skip
                    debug!("{} not installed, skipping", channel.name());
                }
                Err(e) => {
                    // Channel exists but couldn't be read — real failure
                    let msg = format!("{}: {}", channel.name(), e);
                    warn!("Failed to scan {}", msg);
                    result.errors.push(msg);
                    result.failed_channels.push(channel.clone());
                    let err_str = e.to_string();
                    if err_str.contains("Permission denied") || err_str.contains("Access is denied") {
                        result.blocked_channels.push(channel);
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

    /// Returns Ok(None) when the channel is not installed,
    /// Ok(Some(accounts)) on success, Err on a real read failure.
    fn scan_channel(channel: &ChromeChannel) -> Result<Option<Vec<Account>>, Box<dyn std::error::Error>> {
        let data_dir = match channel.data_directory() {
            Some(d) => d,
            None => return Ok(None),
        };

        // Channel not installed
        if !data_dir.exists() {
            return Ok(None);
        }

        let local_state_path = data_dir.join("Local State");
        if !local_state_path.exists() {
            return Ok(None);
        }

        let data = fs::read_to_string(&local_state_path)?;

        // Chrome's Local State is large and versioned; parse leniently
        let local_state: serde_json::Value = serde_json::from_str(&data)?;
        let info_cache = local_state
            .pointer("/profile/info_cache")
            .and_then(|v| v.as_object())
            .cloned()
            .unwrap_or_default();

        let mut accounts = Vec::new();

        for (dir_name, profile_json) in &info_cache {
            if !Self::is_valid_profile_directory(dir_name) {
                continue;
            }

            let profile_dir = data_dir.join(dir_name);
            if !profile_dir.exists() {
                continue;
            }

            let name = profile_json.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let gaia_given_name = profile_json.get("gaia_given_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let user_name = profile_json.get("user_name").and_then(|v| v.as_str()).map(|s| s.to_string());

            let display_name = if !gaia_given_name.is_empty() {
                gaia_given_name
            } else if !name.is_empty() {
                name.clone()
            } else {
                "Unknown".to_string()
            };

            let avatar_data = Self::load_avatar(&profile_dir);

            let account = Account::new(
                dir_name.clone(),
                channel.clone(),
                display_name,
                user_name,
                avatar_data,
                name,
            );

            accounts.push(account);
        }

        // Sort: Default first, then Profile 1, 2, ...
        accounts.sort_by(|a, b| {
            if a.profile_directory == "Default" { return std::cmp::Ordering::Less; }
            if b.profile_directory == "Default" { return std::cmp::Ordering::Greater; }
            a.profile_directory.cmp(&b.profile_directory)
        });

        Ok(Some(accounts))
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
                    errors: vec![],
                }
            }
        }
    }
}
