use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MODULE_KEY: &str = "commands";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandTemplate {
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandContext {
    pub guild_id: String,
    pub user_id: String,
    pub username: Option<String>,
    pub args: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandPreview {
    pub content: String,
}

impl CommandTemplate {
    pub fn from_json(value: Value) -> Result<Self> {
        let content = value
            .get("content")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| anyhow::anyhow!("custom command template requires content"))?
            .to_owned();
        validate_content(&content)?;
        Ok(Self { content })
    }
}

pub fn render_template(
    template: &CommandTemplate,
    context: &CommandContext,
) -> Result<CommandPreview> {
    validate_content(&template.content)?;
    let username = context.username.as_deref().unwrap_or("member");
    let content = template
        .content
        .replace("{guild_id}", &context.guild_id)
        .replace("{user_id}", &context.user_id)
        .replace("{username}", username)
        .replace("{mention}", &format!("<@{}>", context.user_id))
        .replace("{args}", &context.args);
    validate_content(&content)?;
    Ok(CommandPreview { content })
}

pub fn validate_command_name(name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() {
        bail!("custom command name cannot be empty");
    }
    if name.len() > 32 {
        bail!("custom command name must be 32 characters or fewer");
    }
    if !name
        .chars()
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-')
    {
        bail!("custom command name must use lowercase letters, numbers, hyphen, or underscore");
    }
    Ok(())
}

fn validate_content(content: &str) -> Result<()> {
    if content.trim().is_empty() {
        bail!("custom command content cannot be empty");
    }
    if content.chars().count() > 2000 {
        bail!("custom command content must be 2000 characters or fewer");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_names() {
        assert!(validate_command_name("hello_there").is_ok());
        assert!(validate_command_name("Hello").is_err());
    }

    #[test]
    fn renders_placeholders() {
        let template = CommandTemplate {
            content: "Hi {mention}, args={args}".to_owned(),
        };
        let preview = render_template(
            &template,
            &CommandContext {
                guild_id: "guild".to_owned(),
                user_id: "123".to_owned(),
                username: None,
                args: "one two".to_owned(),
            },
        )
        .unwrap();

        assert_eq!(preview.content, "Hi <@123>, args=one two");
    }
}
