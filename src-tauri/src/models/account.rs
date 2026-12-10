use serde::{Deserialize, Serialize};
use super::chrome_channel::ChromeChannel;

/// A Chrome account / profile
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    /// Unique ID: "{channel}:{profile_directory}"
    pub id: String,
    /// Chrome profile directory name, e.g. "Default" or "Profile 1"
    pub profile_directory: String,
    /// Chrome channel (stable, beta, dev, canary)
    pub channel: ChromeChannel,
    /// Display name from Chrome profile
    pub display_name: String,
    /// Email address (Google account)
    pub email: Option<String>,
    /// Base64-encoded avatar image data
    pub avatar_data: Option<String>,
    /// Profile name (from Local State)
    pub local_name: String,
    /// Text used for search (combination of name, email, profile directory)
    pub search_text: String,
}

impl Account {
    pub fn new(
        profile_directory: String,
        channel: ChromeChannel,
        display_name: String,
        email: Option<String>,
        avatar_data: Option<String>,
        local_name: String,
    ) -> Self {
        let id = format!("{}:{}", channel.id(), profile_directory);
        let search_text = format!(
            "{} {} {}",
            display_name,
            email.as_deref().unwrap_or(""),
            profile_directory
        )
        .to_lowercase();

        Self {
            id,
            profile_directory,
            channel,
            display_name,
            email,
            avatar_data,
            local_name,
            search_text,
        }
    }
}

/// Decoded Chrome Local State JSON structure
#[derive(Debug, Deserialize)]
pub struct ChromeLocalState {
    pub profile: Option<ChromeProfilesState>,
}

#[derive(Debug, Deserialize)]
pub struct ChromeProfilesState {
    pub info_cache: Option<std::collections::HashMap<String, ChromeProfileInfo>>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ChromeProfileInfo {
    pub name: Option<String>,
    #[serde(rename = "user_name")]
    pub user_name: Option<String>,
    #[serde(rename = "gaia_given_name")]
    pub gaia_given_name: Option<String>,
    #[serde(rename = "last_downloaded_gaia_picture_url_with_size")]
    pub avatar_url: Option<String>,
}

/// Account check result for tracking Google sign-in status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CheckResult {
    SignedIn,
    SignedOut,
    Unknown,
}

impl CheckResult {
    pub fn label(&self) -> &str {
        match self {
            CheckResult::SignedIn => "Signed In",
            CheckResult::SignedOut => "Signed Out",
            CheckResult::Unknown => "Not checked",
        }
    }
}

/// Sort preference for account list
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub enum SortPreference {
    #[default]
    Email,
    Frequency,
    Recent,
}

impl SortPreference {
    pub fn label(&self) -> &str {
        match self {
            SortPreference::Email => "Email",
            SortPreference::Frequency => "Most Used",
            SortPreference::Recent => "Recently Used",
        }
    }

    pub fn all_cases() -> Vec<SortPreference> {
        vec![
            SortPreference::Email,
            SortPreference::Frequency,
            SortPreference::Recent,
        ]
    }
}
