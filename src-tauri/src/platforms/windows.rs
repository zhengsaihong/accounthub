use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use crate::models::account::Account;
use crate::models::chrome_channel::{ChromeChannel, paths_equal};
use crate::services::command_line::flag_value;
use crate::services::launch_error::{LaunchError, SwitchOutcome};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Deserialize)]
struct ChromeProcess {
    exe: String,
    cmd: String,
    title: String,
}

pub fn switch_profile(account: &Account) -> SwitchOutcome {
    if !channel_is_running(account.channel) {
        return SwitchOutcome::NotOpen;
    }
    let Some(executable) = account.channel.executable() else {
        return SwitchOutcome::Failed(LaunchError::ExecutableNotFound(
            account.channel.name().to_string(),
        ));
    };
    match Command::new(executable)
        .arg(format!("--profile-directory={}", account.profile_directory))
        .spawn()
    {
        Ok(_) => SwitchOutcome::Switched,
        Err(error) => SwitchOutcome::Failed(LaunchError::ProcessStartFailed(error.to_string())),
    }
}

pub fn open_account_ids(channel: ChromeChannel, accounts: &[Account]) -> Option<Vec<String>> {
    let processes = chrome_processes().ok()?;
    let Some(data_dir) = channel.data_directory() else {
        return Some(Vec::new());
    };
    let mut ids = Vec::new();
    for process in processes {
        if process.title.trim().is_empty() || !channel_owns(channel, &process.exe) {
            continue;
        }
        if flag_value(&process.cmd, "type").is_some() {
            continue;
        }
        if let Some(user_data) = flag_value(&process.cmd, "user-data-dir")
            && !paths_equal(Path::new(&user_data), &data_dir)
        {
            continue;
        }
        let directory =
            flag_value(&process.cmd, "profile-directory").unwrap_or_else(|| "Default".to_string());
        if let Some(account) = accounts
            .iter()
            .find(|account| account.profile_directory == directory)
        {
            ids.push(account.id.clone());
        }
    }
    ids.sort();
    ids.dedup();
    Some(ids)
}

fn channel_is_running(channel: ChromeChannel) -> bool {
    chrome_processes().ok().is_some_and(|processes| {
        processes
            .iter()
            .any(|process| channel_owns(channel, &process.exe))
    })
}

fn channel_owns(channel: ChromeChannel, executable: &str) -> bool {
    channel
        .executable_candidates()
        .iter()
        .any(|candidate| paths_equal(candidate, Path::new(executable)))
}

fn chrome_processes() -> Result<Vec<ChromeProcess>, String> {
    let script = r#"
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$titles = @{}
Get-Process -Name chrome -ErrorAction SilentlyContinue | ForEach-Object { $titles[$_.Id] = [string]$_.MainWindowTitle }
$rows = @(Get-CimInstance Win32_Process -Filter "Name = 'chrome.exe'" | ForEach-Object {
  if ($_.ExecutablePath) {
    [PSCustomObject]@{
      exe = [string]$_.ExecutablePath
      cmd = [string]$_.CommandLine
      title = [string]$titles[[int]$_.ProcessId]
    }
  }
})
$json = if ($rows.Count -eq 0) { '[]' } else { ConvertTo-Json -InputObject $rows -Compress }
[Console]::Out.Write($json)
"#;
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let value: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("invalid PowerShell process output: {error}"))?;
    let items = match value {
        serde_json::Value::Array(items) => items,
        serde_json::Value::Object(_) => vec![value],
        serde_json::Value::Null => Vec::new(),
        _ => return Err("unexpected process list".into()),
    };
    Ok(items
        .into_iter()
        .filter_map(|item| serde_json::from_value(item).ok())
        .collect())
}
