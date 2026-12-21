pub fn prefers_chinese() -> bool {
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleLanguages"])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout).to_ascii_lowercase();
            if let Some(first) = text
                .split('"')
                .find(|part| !part.is_empty() && part.contains('-'))
            {
                return first.starts_with("zh");
            }
        }
    }
    for key in ["LANG", "LC_ALL", "LC_MESSAGES"] {
        if let Ok(value) = std::env::var(key) {
            let value = value.to_ascii_lowercase();
            if value.starts_with("zh") {
                return true;
            }
            if !value.is_empty() && value != "c" && !value.starts_with("c.") {
                return false;
            }
        }
    }
    false
}

pub fn platform_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "other"
    }
}
