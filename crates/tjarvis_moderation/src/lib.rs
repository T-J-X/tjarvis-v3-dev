use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MODULE_KEY: &str = "moderation";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Warn,
    Timeout,
    Kick,
    Ban,
    Unban,
    Purge,
    Slowmode,
    Lock,
}

impl ActionKind {
    pub fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "warn" | "warning" => Ok(Self::Warn),
            "timeout" => Ok(Self::Timeout),
            "kick" => Ok(Self::Kick),
            "ban" => Ok(Self::Ban),
            "unban" => Ok(Self::Unban),
            "purge" => Ok(Self::Purge),
            "slowmode" => Ok(Self::Slowmode),
            "lock" | "lockdown" => Ok(Self::Lock),
            other => bail!("unsupported moderation action kind: {other}"),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Warn => "warn",
            Self::Timeout => "timeout",
            Self::Kick => "kick",
            Self::Ban => "ban",
            Self::Unban => "unban",
            Self::Purge => "purge",
            Self::Slowmode => "slowmode",
            Self::Lock => "lock",
        }
    }

    pub const fn requires_discord_write(self) -> bool {
        !matches!(self, Self::Warn)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModerationActionPlan {
    pub action_kind: ActionKind,
    pub dry_run: bool,
    pub status: String,
    pub reason: Option<String>,
    pub result: Value,
}

pub fn plan_dry_run_action(
    action_kind: ActionKind,
    reason: Option<String>,
    metadata: Value,
) -> ModerationActionPlan {
    plan_action(action_kind, reason, metadata, true)
}

pub fn plan_action(
    action_kind: ActionKind,
    reason: Option<String>,
    metadata: Value,
    dry_run: bool,
) -> ModerationActionPlan {
    ModerationActionPlan {
        action_kind,
        dry_run,
        status: if dry_run { "dry_run" } else { "queued" }.to_owned(),
        reason,
        result: serde_json::json!({
            "metadata": metadata,
            "requires_discord_write": action_kind.requires_discord_write(),
            "note": if dry_run {
                "dry-run only; no Discord moderation action was sent"
            } else {
                "live moderation action queued for the durable executor"
            },
        }),
    }
}

pub fn normalize_case_kind(value: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty() {
        bail!("moderation case kind cannot be empty");
    }
    Ok(value.to_ascii_lowercase().replace('-', "_"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_action_aliases() {
        assert_eq!(ActionKind::parse("warning").unwrap(), ActionKind::Warn);
        assert_eq!(ActionKind::parse("lockdown").unwrap(), ActionKind::Lock);
    }

    #[test]
    fn dry_run_plan_never_sends_discord_action() {
        let plan = plan_dry_run_action(
            ActionKind::Ban,
            Some("test".to_owned()),
            serde_json::json!({ "days": 1 }),
        );

        assert!(plan.dry_run);
        assert_eq!(plan.status, "dry_run");
        assert_eq!(plan.action_kind.as_str(), "ban");
    }

    #[test]
    fn live_warn_is_local_but_queued() {
        let plan = plan_action(ActionKind::Warn, None, serde_json::json!({}), false);
        assert!(!plan.dry_run);
        assert_eq!(plan.status, "queued");
        assert!(!plan.action_kind.requires_discord_write());
    }
}
