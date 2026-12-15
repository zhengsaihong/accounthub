use std::collections::BTreeMap;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::store::{app_file, save_json};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageStats {
    #[serde(default)]
    pub launch_counts: BTreeMap<String, u32>,
    #[serde(default)]
    pub last_launched: BTreeMap<String, i64>,
}

impl UsageStats {
    pub fn load() -> Self {
        let Some(path) = app_file("usage.json") else {
            return Self::default();
        };
        fs::read(&path)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default()
    }

    pub fn record_launch(&mut self, account_id: &str) {
        *self
            .launch_counts
            .entry(account_id.to_string())
            .or_insert(0) += 1;
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as i64)
            .unwrap_or(0);
        self.last_launched.insert(account_id.to_string(), millis);
        // A stats write failure cannot undo a successful Chrome launch.
        let _ = save_json("usage.json", self);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountCheck {
    pub result: String,
    pub date: i64,
}

pub fn load_checks() -> BTreeMap<String, AccountCheck> {
    let Some(path) = app_file("checks.json") else {
        return BTreeMap::new();
    };
    fs::read(&path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

pub fn valid_check_result(result: &str) -> bool {
    matches!(result, "usable" | "signInRequired" | "verificationRequired")
}
