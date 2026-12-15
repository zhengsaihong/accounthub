use serde::{Deserialize, Serialize};

use super::chrome_channel::ChromeChannel;
use super::profile::ProfileRecord;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub channel: ChromeChannel,
    pub profile_directory: String,
    pub display_name: String,
    pub email: Option<String>,
    pub local_name: String,
    pub menu_title: String,
    pub window_profile_name: String,
    pub avatar_data: Option<String>,
    pub search_text: String,
}

impl Account {
    pub fn from_profile(
        channel: ChromeChannel,
        profile_directory: String,
        profile: &ProfileRecord,
        others: &[ProfileRecord],
        avatar_data: Option<String>,
    ) -> Self {
        let menu_title = profile.menu_title(others);
        let email = profile.user_name.clone().filter(|email| !email.is_empty());
        Self {
            id: format!("{}:{profile_directory}", channel.id()),
            channel,
            profile_directory,
            display_name: profile.display_name(),
            search_text: profile.search_text(),
            local_name: profile.local_name(),
            window_profile_name: profile.window_profile_name(&menu_title),
            menu_title,
            avatar_data,
            email,
        }
    }
}

pub fn is_valid_profile_directory(name: &str) -> bool {
    if name == "Default" {
        return true;
    }
    let Some(suffix) = name.strip_prefix("Profile ") else {
        return false;
    };
    !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_default_and_numbered_profiles_only() {
        assert!(is_valid_profile_directory("Default"));
        assert!(is_valid_profile_directory("Profile 1"));
        assert!(is_valid_profile_directory("Profile 12"));
        assert!(!is_valid_profile_directory("Profile"));
        assert!(!is_valid_profile_directory("Profile abc"));
        assert!(!is_valid_profile_directory("System Profile"));
        assert!(!is_valid_profile_directory("Guest Profile"));
    }
}
