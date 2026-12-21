#[derive(Debug, Clone)]
pub enum LaunchError {
    ExecutableNotFound(String),
    ProcessStartFailed(String),
    AccessibilityDisabled,
    ProfileNotInMenu,
    ActionFailed,
    ChannelNotReady,
    InvalidUrl,
}

impl LaunchError {
    pub fn code(&self) -> String {
        match self {
            Self::ExecutableNotFound(name) => format!("executable-not-found:{name}"),
            Self::ProcessStartFailed(message) => format!("process-start-failed:{message}"),
            Self::AccessibilityDisabled => "accessibility-disabled".into(),
            Self::ProfileNotInMenu => "profile-not-in-menu".into(),
            Self::ActionFailed => "action-failed".into(),
            Self::ChannelNotReady => "channel-not-ready".into(),
            Self::InvalidUrl => "invalid-url".into(),
        }
    }
}

impl std::fmt::Display for LaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

#[derive(Debug)]
pub enum SwitchOutcome {
    Switched,
    NotOpen,
    Failed(LaunchError),
}
