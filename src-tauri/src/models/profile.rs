#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileRecord {
    pub name: String,
    pub user_name: Option<String>,
    pub gaia_name: Option<String>,
    pub gaia_given_name: Option<String>,
    pub gaia_picture_file_name: Option<String>,
    pub is_using_default_name: Option<bool>,
    pub enterprise_label: Option<String>,
}

fn nonempty(value: Option<String>) -> Option<String> {
    value.filter(|text| !text.is_empty())
}

fn eq_ignore_case(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}

impl ProfileRecord {
    pub fn local_name(&self) -> String {
        nonempty(self.enterprise_label.clone()).unwrap_or_else(|| self.name.clone())
    }

    pub fn menu_given_name(&self) -> String {
        nonempty(self.gaia_given_name.clone())
            .or_else(|| self.gaia_name.clone())
            .unwrap_or_default()
    }

    pub fn has_custom_name(&self) -> bool {
        self.is_using_default_name != Some(true) || self.local_name() != self.name
    }

    /// Chrome's Profiles menu title, including the local name only when it disambiguates.
    pub fn menu_title(&self, others: &[Self]) -> String {
        let given = self.menu_given_name();
        if given.is_empty() {
            return self.local_name();
        }
        if eq_ignore_case(&given, &self.local_name()) {
            return given;
        }
        let needs_disambiguation = others.iter().any(|other| {
            other.menu_given_name() == given
                && (!other.has_custom_name() || eq_ignore_case(&given, &other.local_name()))
        });
        if self.has_custom_name() || needs_disambiguation {
            format!("{given} ({})", self.local_name())
        } else {
            given
        }
    }

    pub fn display_name(&self) -> String {
        nonempty(self.gaia_name.clone()).unwrap_or_else(|| self.name.clone())
    }

    pub fn window_profile_name(&self, menu_title: &str) -> String {
        if self.is_using_default_name == Some(true)
            && self.menu_given_name().is_empty()
            && nonempty(self.user_name.clone()).is_some()
        {
            return self.user_name.clone().unwrap_or_default();
        }
        menu_title.to_string()
    }

    pub fn search_text(&self) -> String {
        [
            self.name.as_str(),
            self.user_name.as_deref().unwrap_or(""),
            self.gaia_name.as_deref().unwrap_or(""),
            self.gaia_given_name.as_deref().unwrap_or(""),
        ]
        .join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(name: &str, given: &str, custom: bool) -> ProfileRecord {
        ProfileRecord {
            name: name.into(),
            user_name: None,
            gaia_name: Some(given.into()),
            gaia_given_name: Some(given.into()),
            gaia_picture_file_name: None,
            is_using_default_name: Some(!custom),
            enterprise_label: None,
        }
    }

    #[test]
    fn disambiguates_shared_given_names() {
        let default = profile("Person 1", "Ann", false);
        let work = profile("Work", "Ann", true);
        assert_eq!(default.menu_title(std::slice::from_ref(&work)), "Ann");
        assert_eq!(work.menu_title(&[default]), "Ann (Work)");
    }

    #[test]
    fn uses_email_as_window_name_for_unnamed_default_profile() {
        let profile = ProfileRecord {
            name: "Person 1".into(),
            user_name: Some("ann@example.com".into()),
            gaia_name: None,
            gaia_given_name: None,
            gaia_picture_file_name: None,
            is_using_default_name: Some(true),
            enterprise_label: None,
        };
        let title = profile.menu_title(&[]);
        assert_eq!(title, "Person 1");
        assert_eq!(profile.window_profile_name(&title), "ann@example.com");
    }
}
