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
}
