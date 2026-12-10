use std::collections::HashMap;
use std::fs;

use chrono::{DateTime, Utc};
use log::warn;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageStats {
    pub launch_counts: HashMap<String, u32>,
    pub last_launched: HashMap<String, DateTime<Utc>>,
}

impl UsageStats {
    pub fn load() -> Self {
        match Self::cache_path() {
            Some(path) if path.exists() => {
                match fs::read(&path) {
                    Ok(data) => serde_json::from_slice(&data).unwrap_or_default(),
                    Err(e) => {
                        warn!("Failed to load usage stats: {}", e);
                        Self::default()
                    }
                }
            }
            _ => Self::default(),
        }
    }

    pub fn record_launch(&mut self, account_id: &str) {
        *self.launch_counts.entry(account_id.to_string()).or_insert(0) += 1;
        self.last_launched
            .insert(account_id.to_string(), Utc::now());
        if let Err(e) = self.save() {
            warn!("Failed to save usage stats: {}", e);
        }
    }

    pub fn launch_count(&self, account_id: &str) -> u32 {
        self.launch_counts.get(account_id).copied().unwrap_or(0)
    }

    pub fn last_launch(&self, account_id: &str) -> Option<DateTime<Utc>> {
        self.last_launched.get(account_id).copied()
    }

    fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(path) = Self::cache_path() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let data = serde_json::to_vec_pretty(self)?;
            fs::write(path, data)?;
        }
        Ok(())
    }

    fn cache_path() -> Option<std::path::PathBuf> {
        dirs::cache_dir().map(|d| d.join("accounthub").join("usage_stats.json"))
    }
}
