use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MODULE_KEY: &str = "onboarding";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OnboardingTemplate {
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MemberContext {
    pub guild_id: String,
    pub user_id: String,
    pub username: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OnboardingPreview {
    pub content: String,
}

impl OnboardingTemplate {
    pub fn from_json(value: Value, default_content: &str) -> Result<Self> {
        let content = value
            .get("content")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(default_content)
            .to_owned();
        validate_content(&content)?;
        Ok(Self { content })
    }
}

pub fn render_template(
    template: &OnboardingTemplate,
    context: &MemberContext,
) -> Result<OnboardingPreview> {
    validate_content(&template.content)?;
    let username = context.username.as_deref().unwrap_or("member");
    let content = template
        .content
        .replace("{guild_id}", &context.guild_id)
        .replace("{user_id}", &context.user_id)
        .replace("{username}", username)
        .replace("{mention}", &format!("<@{}>", context.user_id));
    validate_content(&content).context("rendered onboarding content is invalid")?;
    Ok(OnboardingPreview { content })
}

pub fn default_welcome_content() -> &'static str {
    "Welcome {mention}!"
}

pub fn default_goodbye_content() -> &'static str {
    "{username} left the server."
}

fn validate_content(content: &str) -> Result<()> {
    if content.trim().is_empty() {
        bail!("onboarding template content cannot be empty");
    }
    if content.chars().count() > 2000 {
        bail!("onboarding template content must be 2000 characters or fewer");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_member_placeholders() {
        let template = OnboardingTemplate {
            content: "Welcome {mention} to {guild_id}, {username}".to_owned(),
        };
        let preview = render_template(
            &template,
            &MemberContext {
                guild_id: "guild".to_owned(),
                user_id: "123".to_owned(),
                username: Some("Terry".to_owned()),
            },
        )
        .unwrap();

        assert_eq!(preview.content, "Welcome <@123> to guild, Terry");
    }

    #[test]
    fn json_template_uses_default_content() {
        let template =
            OnboardingTemplate::from_json(serde_json::json!({}), default_welcome_content())
                .unwrap();

        assert_eq!(template.content, "Welcome {mention}!");
    }
}
