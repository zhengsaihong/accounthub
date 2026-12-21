#[cfg(any(target_os = "windows", test))]
/// Read one Chrome flag from a process command line.
/// `Profile 1` stays intact when it is not quoted.
pub fn flag_value(command: &str, flag: &str) -> Option<String> {
    let mut quoted = false;
    let mut args = command
        .split(|ch: char| {
            if ch == '"' {
                quoted = !quoted;
            }
            !quoted && ch.is_ascii_whitespace()
        })
        .filter(|arg| !arg.is_empty());
    let needle = format!("--{flag}");
    while let Some(arg) = args.next() {
        let arg = arg.trim_matches('"');
        if arg == "--" {
            break;
        }
        let Some(rest) = arg.strip_prefix(&needle) else {
            continue;
        };
        let value = if rest.is_empty() {
            args.next()?
        } else if let Some(value) = rest.strip_prefix('=') {
            value
        } else {
            continue;
        };
        let value = value.trim_matches('"');
        if value.is_empty() || value.starts_with("--") {
            return None;
        }
        if flag == "profile-directory" && value == "Profile" {
            let number = args.next()?;
            return number
                .bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| format!("Profile {number}"));
        }
        return Some(value.to_string());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_whole_quoted_flags_and_ignores_embedded_flags() {
        let command = r#""C:\Program Files\Chrome\chrome.exe" "--profile-directory=Profile 12" "--user-data-dir=C:\测试\User Data""#;
        assert_eq!(
            flag_value(command, "profile-directory").as_deref(),
            Some("Profile 12")
        );
        assert_eq!(
            flag_value(command, "user-data-dir").as_deref(),
            Some(r"C:\测试\User Data")
        );
        let other = r#"chrome.exe --label="text --profile-directory=Profile 3" --profile-directory=Default"#;
        assert_eq!(
            flag_value(other, "profile-directory").as_deref(),
            Some("Default")
        );
        assert_eq!(
            flag_value(
                "chrome.exe --profile-directory --other",
                "profile-directory"
            ),
            None
        );
    }

    #[test]
    fn reads_profile_directory_flags() {
        assert_eq!(
            flag_value(
                r#"chrome.exe --profile-directory="Profile 1" --flag"#,
                "profile-directory"
            )
            .as_deref(),
            Some("Profile 1")
        );
        assert_eq!(
            flag_value(
                "chrome.exe --profile-directory=Profile 2 --type=gpu-process",
                "profile-directory"
            )
            .as_deref(),
            Some("Profile 2")
        );
        assert_eq!(
            flag_value(
                "chrome.exe --profile-directory=Default",
                "profile-directory"
            )
            .as_deref(),
            Some("Default")
        );
        assert_eq!(
            flag_value(
                "chrome.exe --some-value=prefix--profile-directory=Profile 3",
                "profile-directory"
            ),
            None
        );
    }
}
