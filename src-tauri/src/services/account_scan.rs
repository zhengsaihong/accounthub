use std::fs;
use std::path::Path;

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;

use crate::models::account::{Account, is_valid_profile_directory};
use crate::models::chrome_channel::{ChromeChannel, resolve_data_directory};
use crate::models::profile::ProfileRecord;
use crate::services::store::{app_file, save_json};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub accounts: Vec<Account>,
    pub ready_channels: Vec<ChromeChannel>,
    pub failed_channels: Vec<ChromeChannel>,
    pub blocked_channels: Vec<ChromeChannel>,
}

pub fn cached_accounts() -> Vec<Account> {
    let Some(path) = app_file("accounts.json") else {
        return Vec::new();
    };
    fs::read(path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

pub fn scan(previous: &[Account], selected: Option<&Path>) -> ScanResult {
    let mut result = ScanResult {
        accounts: Vec::new(),
        ready_channels: Vec::new(),
        failed_channels: Vec::new(),
        blocked_channels: Vec::new(),
    };

    for channel in ChromeChannel::all() {
        let Some(directory) = resolve_data_directory(channel, selected) else {
            continue;
        };
        match scan_directory(channel, &directory) {
            Ok(accounts) => {
                log::info!("scanned {}: {} accounts", channel.name(), accounts.len());
                result.accounts.extend(accounts);
                result.ready_channels.push(channel);
            }
            Err(ScanError::Missing) => {}
            Err(ScanError::Failed { blocked, message }) => {
                log::warn!("failed to scan {}: {message}", channel.name());
                result.failed_channels.push(channel);
                if blocked {
                    result.blocked_channels.push(channel);
                }
                result.accounts.extend(
                    previous
                        .iter()
                        .filter(|account| account.channel == channel)
                        .cloned(),
                );
            }
        }
    }

    if !result.ready_channels.is_empty() || result.failed_channels.is_empty() {
        let _ = save_json("accounts.json", &result.accounts);
    }
    result
}

#[derive(Debug)]
enum ScanError {
    Missing,
    Failed { blocked: bool, message: String },
}

fn scan_directory(channel: ChromeChannel, directory: &Path) -> Result<Vec<Account>, ScanError> {
    match fs::metadata(directory) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => {
            return Err(ScanError::Failed {
                blocked: false,
                message: "Chrome data path is not a directory".into(),
            });
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(ScanError::Missing);
        }
        Err(error) => {
            return Err(ScanError::Failed {
                blocked: error.kind() == std::io::ErrorKind::PermissionDenied,
                message: error.to_string(),
            });
        }
    }

    let state_path = directory.join("Local State");
    let data = match fs::read_to_string(&state_path) {
        Ok(data) => data,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(ScanError::Missing);
        }
        Err(error) => {
            return Err(ScanError::Failed {
                blocked: error.kind() == std::io::ErrorKind::PermissionDenied,
                message: error.to_string(),
            });
        }
    };
    let state: serde_json::Value =
        serde_json::from_str(&data).map_err(|error| ScanError::Failed {
            blocked: false,
            message: error.to_string(),
        })?;
    let Some(cache) = state
        .pointer("/profile/info_cache")
        .and_then(|value| value.as_object())
    else {
        return Ok(Vec::new());
    };

    let parsed: Vec<(String, ProfileRecord)> = cache
        .iter()
        .filter(|(name, _)| is_valid_profile_directory(name))
        .map(|(name, value)| (name.clone(), profile_from_json(value)))
        .collect();
    let profiles: Vec<ProfileRecord> = parsed.iter().map(|(_, profile)| profile.clone()).collect();

    Ok(parsed
        .iter()
        .enumerate()
        .map(|(index, (directory_name, profile))| {
            let others: Vec<ProfileRecord> = profiles
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, profile)| profile.clone())
                .collect();
            let avatar = load_avatar(
                directory,
                directory_name,
                profile.gaia_picture_file_name.as_deref(),
            );
            Account::from_profile(channel, directory_name.clone(), profile, &others, avatar)
        })
        .collect())
}

fn profile_from_json(value: &serde_json::Value) -> ProfileRecord {
    ProfileRecord {
        name: string_field(value, "name").unwrap_or_default(),
        user_name: string_field(value, "user_name"),
        gaia_name: string_field(value, "gaia_name"),
        gaia_given_name: string_field(value, "gaia_given_name"),
        gaia_picture_file_name: string_field(value, "gaia_picture_file_name"),
        is_using_default_name: value
            .get("is_using_default_name")
            .and_then(|item| item.as_bool()),
        enterprise_label: string_field(value, "enterprise_label"),
    }
}

fn string_field(value: &serde_json::Value, name: &str) -> Option<String> {
    value
        .get(name)
        .and_then(|item| item.as_str())
        .map(str::to_string)
}

fn load_avatar(channel_dir: &Path, profile_dir: &str, file_name: Option<&str>) -> Option<String> {
    if file_name? != "Google Profile Picture.png" {
        return None;
    }
    let bytes = fs::read(
        channel_dir
            .join(profile_dir)
            .join("Google Profile Picture.png"),
    )
    .ok()?;
    Some(STANDARD.encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_profiles_and_avatar_from_a_local_state_file() {
        let root = std::env::temp_dir().join(format!("accounthub-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let profile = root.join("Default");
        fs::create_dir_all(&profile).unwrap();
        fs::write(profile.join("Google Profile Picture.png"), b"png").unwrap();
        fs::write(
            root.join("Local State"),
            r#"{"profile":{"info_cache":{
                "Default":{"name":"Person 1","user_name":"ann@example.com","gaia_name":"Ann Smith","gaia_given_name":"Ann","gaia_picture_file_name":"Google Profile Picture.png","is_using_default_name":true},
                "System Profile":{"name":"System"}
            }}}"#,
        )
        .unwrap();

        let accounts = scan_directory(ChromeChannel::Stable, &root).unwrap();
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].display_name, "Ann Smith");
        assert_eq!(accounts[0].email.as_deref(), Some("ann@example.com"));
        assert_eq!(accounts[0].menu_title, "Ann");
        assert!(accounts[0].avatar_data.is_some());
        let _ = fs::remove_dir_all(root);
    }
}
