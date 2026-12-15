use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct NamedAccount<'a> {
    pub id: &'a str,
    pub window_profile_name: &'a str,
}

/// Chrome puts the profile name at the end of the accessible window title.
pub fn match_open_account_ids(titles: &[String], accounts: &[NamedAccount<'_>]) -> Vec<String> {
    let mut groups: HashMap<&str, Vec<&str>> = HashMap::new();
    for account in accounts {
        groups
            .entry(account.window_profile_name)
            .or_default()
            .push(account.id);
    }
    let mut names: Vec<&str> = groups.keys().copied().collect();
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));

    let mut ids = Vec::new();
    for title in titles {
        let Some(name) = names
            .iter()
            .copied()
            .find(|name| title_has_profile(title, name))
        else {
            continue;
        };
        let Some(matches) = groups.get(name) else {
            continue;
        };
        if matches.len() == 1 {
            ids.push(matches[0].to_string());
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

fn title_has_profile(title: &str, name: &str) -> bool {
    title.ends_with(&format!(" - {name}")) || title.contains(&format!(" - {name} - "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_longest_unique_profile_suffix() {
        let accounts = [
            NamedAccount {
                id: "a",
                window_profile_name: "Ann",
            },
            NamedAccount {
                id: "b",
                window_profile_name: "Ann (Work)",
            },
        ];
        let titles = vec![
            "Inbox - Ann".to_string(),
            "Docs - Ann (Work) - Google Chrome".to_string(),
        ];
        let ids = match_open_account_ids(&titles, &accounts);
        assert_eq!(ids, vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn ignores_ambiguous_profile_names() {
        let accounts = [
            NamedAccount {
                id: "a",
                window_profile_name: "Ann",
            },
            NamedAccount {
                id: "b",
                window_profile_name: "Ann",
            },
        ];
        let titles = vec!["Inbox - Ann".to_string()];
        assert!(match_open_account_ids(&titles, &accounts).is_empty());
    }
}
