use anyhow::{bail, Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MODULE_KEY: &str = "automod";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuleKind {
    InviteLink,
    MentionSpam,
    Caps,
    Regex,
}

impl RuleKind {
    pub fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "invite_link" | "invite" => Ok(Self::InviteLink),
            "mention_spam" | "mentions" => Ok(Self::MentionSpam),
            "caps" | "caps_spam" => Ok(Self::Caps),
            "regex" => Ok(Self::Regex),
            other => bail!("unsupported automod rule kind: {other}"),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InviteLink => "invite_link",
            Self::MentionSpam => "mention_spam",
            Self::Caps => "caps",
            Self::Regex => "regex",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuleMode {
    Shadow,
    Live,
}

impl RuleMode {
    pub fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "shadow" => Ok(Self::Shadow),
            "live" => Ok(Self::Live),
            other => bail!("unsupported automod mode: {other}"),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Shadow => "shadow",
            Self::Live => "live",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomodRule {
    pub id: Option<String>,
    pub rule_kind: RuleKind,
    pub mode: RuleMode,
    pub enabled: bool,
    pub config: RuleConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageContext {
    pub guild_id: String,
    pub channel_id: String,
    pub user_id: String,
    pub message_id: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RuleConfig {
    pub action_kind: String,
    pub max_mentions: usize,
    pub caps_ratio: f32,
    pub min_caps_letters: usize,
    pub pattern: Option<String>,
    pub timeout_seconds: Option<i64>,
    pub escalation_level: Option<i32>,
}

impl Default for RuleConfig {
    fn default() -> Self {
        Self {
            action_kind: "log".to_owned(),
            max_mentions: 5,
            caps_ratio: 0.75,
            min_caps_letters: 12,
            pattern: None,
            timeout_seconds: None,
            escalation_level: None,
        }
    }
}

impl RuleConfig {
    pub fn from_json(value: Value) -> Result<Self> {
        if value.is_null() {
            return Ok(Self::default());
        }

        let mut config = Self::default();
        if let Some(action) = string_field(&value, "action_kind") {
            config.action_kind = action;
        }
        if let Some(max_mentions) = value.get("max_mentions").and_then(Value::as_u64) {
            config.max_mentions = max_mentions as usize;
        }
        if let Some(caps_ratio) = value.get("caps_ratio").and_then(Value::as_f64) {
            config.caps_ratio = caps_ratio as f32;
        }
        if let Some(min_caps_letters) = value.get("min_caps_letters").and_then(Value::as_u64) {
            config.min_caps_letters = min_caps_letters as usize;
        }
        config.pattern = string_field(&value, "pattern");
        config.timeout_seconds = timeout_seconds_from_json(&value)?;
        config.escalation_level = value
            .get("escalation_level")
            .or_else(|| value.get("level"))
            .filter(|level| !level.is_null())
            .map(|level| {
                level
                    .as_i64()
                    .and_then(|level| i32::try_from(level).ok())
                    .context("escalation level must be a 32-bit integer")
            })
            .transpose()?;
        Ok(config)
    }

    pub fn action_metadata(&self) -> Value {
        let mut metadata = serde_json::Map::new();
        if let Some(timeout_seconds) = self.timeout_seconds {
            metadata.insert(
                "duration_seconds".to_owned(),
                serde_json::json!(timeout_seconds),
            );
        }
        if let Some(escalation_level) = self.escalation_level {
            metadata.insert(
                "escalation_level".to_owned(),
                serde_json::json!(escalation_level),
            );
        }
        Value::Object(metadata)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DetectionPlan {
    pub rule_kind: RuleKind,
    pub action_kind: String,
    pub action_metadata: Value,
    pub reason: String,
    pub score: f32,
    pub dry_run: bool,
    pub detection: Value,
}

pub fn evaluate_rule(
    rule: &AutomodRule,
    message: &MessageContext,
) -> Result<Option<DetectionPlan>> {
    if !rule.enabled {
        return Ok(None);
    }

    let matched = match rule.rule_kind {
        RuleKind::InviteLink => detect_invite_link(&message.content),
        RuleKind::MentionSpam => detect_mention_spam(&message.content, rule.config.max_mentions),
        RuleKind::Caps => detect_caps(
            &message.content,
            rule.config.caps_ratio,
            rule.config.min_caps_letters,
        ),
        RuleKind::Regex => detect_regex(&message.content, rule.config.pattern.as_deref())?,
    };

    Ok(matched.map(|(reason, score, details)| DetectionPlan {
        rule_kind: rule.rule_kind,
        action_kind: rule.config.action_kind.clone(),
        action_metadata: rule.config.action_metadata(),
        reason,
        score,
        dry_run: rule.mode == RuleMode::Shadow,
        detection: serde_json::json!({
            "rule_kind": rule.rule_kind.as_str(),
            "mode": rule.mode.as_str(),
            "score": score,
            "details": details,
            "message_id": message.message_id,
            "channel_id": message.channel_id,
            "user_id": message.user_id,
        }),
    }))
}

fn timeout_seconds_from_json(value: &Value) -> Result<Option<i64>> {
    for (field, multiplier) in [
        ("timeout_seconds", 1),
        ("duration_seconds", 1),
        ("timeout_minutes", 60),
        ("duration_minutes", 60),
        ("timeout_hours", 3600),
        ("duration_hours", 3600),
    ] {
        let Some(duration) = value.get(field).filter(|value| !value.is_null()) else {
            continue;
        };
        let seconds = duration
            .as_i64()
            .and_then(|duration| duration.checked_mul(multiplier))
            .with_context(|| format!("{field} must be an integer within the timeout range"))?;
        if seconds <= 0 {
            bail!("timeout duration must be greater than zero seconds");
        }
        if seconds > 28 * 24 * 60 * 60 {
            bail!("timeout duration cannot exceed 28 days");
        }
        return Ok(Some(seconds));
    }
    Ok(None)
}

pub fn evaluate_rules(
    rules: &[AutomodRule],
    message: &MessageContext,
) -> Result<Vec<DetectionPlan>> {
    rules
        .iter()
        .map(|rule| evaluate_rule(rule, message))
        .filter_map(|result| result.transpose())
        .collect()
}

fn detect_invite_link(content: &str) -> Option<(String, f32, Value)> {
    let lowered = content.to_ascii_lowercase();
    let matched = lowered.contains("discord.gg/")
        || lowered.contains("discord.com/invite/")
        || lowered.contains("discordapp.com/invite/");
    matched.then(|| {
        (
            "message contains a Discord invite link".to_owned(),
            1.0,
            serde_json::json!({ "contains_invite": true }),
        )
    })
}

fn detect_mention_spam(content: &str, max_mentions: usize) -> Option<(String, f32, Value)> {
    let count = content.matches("<@").count()
        + content.matches("@everyone").count()
        + content.matches("@here").count();
    (count > max_mentions).then(|| {
        (
            format!("message mentions {count} targets"),
            (count as f32 / max_mentions.max(1) as f32).min(10.0),
            serde_json::json!({ "mention_count": count, "max_mentions": max_mentions }),
        )
    })
}

fn detect_caps(
    content: &str,
    threshold: f32,
    min_caps_letters: usize,
) -> Option<(String, f32, Value)> {
    let letters = content.chars().filter(|ch| ch.is_alphabetic()).count();
    let uppercase = content
        .chars()
        .filter(|ch| ch.is_alphabetic() && ch.is_uppercase())
        .count();
    if uppercase < min_caps_letters || letters == 0 {
        return None;
    }
    let ratio = uppercase as f32 / letters as f32;
    (ratio >= threshold).then(|| {
        (
            format!("message has {:.0}% uppercase letters", ratio * 100.0),
            ratio,
            serde_json::json!({
                "uppercase_letters": uppercase,
                "letters": letters,
                "ratio": ratio,
                "threshold": threshold,
            }),
        )
    })
}

fn detect_regex(content: &str, pattern: Option<&str>) -> Result<Option<(String, f32, Value)>> {
    let pattern = pattern.context("regex automod rule requires config.pattern")?;
    let regex = Regex::new(pattern).with_context(|| format!("invalid automod regex: {pattern}"))?;
    Ok(regex.find(content).map(|matched| {
        (
            "message matched configured regex".to_owned(),
            1.0,
            serde_json::json!({
                "pattern": pattern,
                "match_start": matched.start(),
                "match_end": matched.end(),
            }),
        )
    }))
}

fn string_field(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(content: &str) -> MessageContext {
        MessageContext {
            guild_id: "guild".to_owned(),
            channel_id: "channel".to_owned(),
            user_id: "user".to_owned(),
            message_id: "message".to_owned(),
            content: content.to_owned(),
        }
    }

    #[test]
    fn invite_rule_detects_discord_invites() {
        let rule = AutomodRule {
            id: None,
            rule_kind: RuleKind::InviteLink,
            mode: RuleMode::Shadow,
            enabled: true,
            config: RuleConfig {
                action_kind: "delete".to_owned(),
                ..RuleConfig::default()
            },
        };

        let plan = evaluate_rule(&rule, &message("join discord.gg/example"))
            .unwrap()
            .unwrap();
        assert_eq!(plan.action_kind, "delete");
        assert!(plan.dry_run);
    }

    #[test]
    fn parses_timeout_and_escalation_metadata() {
        let config = RuleConfig::from_json(serde_json::json!({
            "action_kind": "timeout",
            "timeout_minutes": 10,
            "escalation_level": 2
        }))
        .unwrap();

        assert_eq!(config.timeout_seconds, Some(600));
        assert_eq!(config.escalation_level, Some(2));
        assert_eq!(
            config.action_metadata(),
            serde_json::json!({
                "duration_seconds": 600,
                "escalation_level": 2
            })
        );
    }

    #[test]
    fn rejects_unsafe_timeout_duration() {
        let error = RuleConfig::from_json(serde_json::json!({
            "action_kind": "timeout",
            "duration_seconds": 0
        }))
        .unwrap_err();

        assert!(error.to_string().contains("greater than zero"));
    }

    #[test]
    fn numeric_rule_fields_reject_overflow_before_planning() {
        for input in [
            serde_json::json!({"duration_hours": i64::MAX}),
            serde_json::json!({"timeout_minutes": i64::MIN}),
            serde_json::json!({"timeout_seconds": u64::MAX}),
            serde_json::json!({"escalation_level": i64::MAX}),
        ] {
            assert!(RuleConfig::from_json(input).is_err());
        }
        let config = RuleConfig::from_json(serde_json::json!({"timeout_hours": 672})).unwrap();
        assert_eq!(config.timeout_seconds, Some(28 * 24 * 60 * 60));
    }

    #[test]
    fn mention_rule_counts_mentions() {
        let rule = AutomodRule {
            id: None,
            rule_kind: RuleKind::MentionSpam,
            mode: RuleMode::Shadow,
            enabled: true,
            config: RuleConfig {
                max_mentions: 2,
                ..RuleConfig::default()
            },
        };

        let plan = evaluate_rule(&rule, &message("<@1> <@2> <@3>"))
            .unwrap()
            .unwrap();
        assert!(plan.reason.contains('3'));
    }

    #[test]
    fn caps_rule_requires_enough_caps() {
        let rule = AutomodRule {
            id: None,
            rule_kind: RuleKind::Caps,
            mode: RuleMode::Shadow,
            enabled: true,
            config: RuleConfig {
                caps_ratio: 0.7,
                min_caps_letters: 5,
                ..RuleConfig::default()
            },
        };

        assert!(evaluate_rule(&rule, &message("LOUD NOISES HERE"))
            .unwrap()
            .is_some());
        assert!(evaluate_rule(&rule, &message("LOUD")).unwrap().is_none());
    }

    #[test]
    fn regex_rule_uses_configured_pattern() {
        let rule = AutomodRule {
            id: None,
            rule_kind: RuleKind::Regex,
            mode: RuleMode::Shadow,
            enabled: true,
            config: RuleConfig {
                pattern: Some("badword".to_owned()),
                ..RuleConfig::default()
            },
        };

        assert!(evaluate_rule(&rule, &message("that is a badword"))
            .unwrap()
            .is_some());
    }
}
