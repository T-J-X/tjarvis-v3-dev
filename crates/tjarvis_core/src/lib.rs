use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    #[error("invalid write mode: {0}")]
    InvalidWriteMode(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WriteMode {
    #[default]
    DryRun,
    Live,
}

impl WriteMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DryRun => "dry_run",
            Self::Live => "live",
        }
    }

    pub const fn allows_live_writes(self) -> bool {
        matches!(self, Self::Live)
    }

    /// Both the daemon and the guild must explicitly opt in to live writes.
    pub fn for_guild(self, requested: Option<&str>) -> Self {
        if !self.allows_live_writes() {
            return Self::DryRun;
        }
        requested
            .and_then(|value| value.parse::<Self>().ok())
            .unwrap_or(Self::DryRun)
    }
}

impl fmt::Display for WriteMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::DryRun => "test_mode",
            Self::Live => "live",
        })
    }
}

impl FromStr for WriteMode {
    type Err = CoreError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "dry_run" | "dry-run" | "dryrun" => Ok(Self::DryRun),
            "live" => Ok(Self::Live),
            other => Err(CoreError::InvalidWriteMode(other.to_owned())),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Readiness {
    Ok,
    Warning,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleHealth {
    pub module_key: String,
    pub enabled: bool,
    pub readiness: Readiness,
    pub last_action: Option<String>,
    pub last_error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_mode_defaults_to_dry_run() {
        assert_eq!(WriteMode::default(), WriteMode::DryRun);
        assert!(!WriteMode::default().allows_live_writes());
    }

    #[test]
    fn write_mode_parses_aliases() {
        assert_eq!("dry-run".parse::<WriteMode>().unwrap(), WriteMode::DryRun);
        assert_eq!("live".parse::<WriteMode>().unwrap(), WriteMode::Live);
    }

    #[test]
    fn guild_writes_require_both_global_and_guild_live_mode() {
        for global in [WriteMode::DryRun, WriteMode::Live] {
            for requested in [None, Some(""), Some("dry_run"), Some("invalid")] {
                assert_eq!(global.for_guild(requested), WriteMode::DryRun);
            }
            for requested in ["live", " LIVE "] {
                assert_eq!(global.for_guild(Some(requested)), global);
            }
        }
    }
}
