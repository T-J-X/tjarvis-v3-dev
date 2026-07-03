use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

pub const MODULE_KEY: &str = "roles";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RolePanelOption {
    pub role_id: String,
    pub label: String,
    pub description: Option<String>,
    pub emoji: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RolePanelPreview {
    pub title: String,
    pub content: String,
}

pub fn build_panel_preview(title: &str, options: &[RolePanelOption]) -> Result<RolePanelPreview> {
    validate_title(title)?;
    if options.is_empty() {
        bail!("role panel requires at least one option");
    }

    let mut lines = vec![format!("Role Panel: {title}")];
    for option in options {
        validate_role_id(&option.role_id)?;
        if option.label.trim().is_empty() {
            bail!("role panel option label cannot be empty");
        }
        let prefix = option.emoji.as_deref().unwrap_or("-");
        let description = option.description.as_deref().unwrap_or("");
        lines.push(format!(
            "{prefix} {} -> <@&{}> {}",
            option.label.trim(),
            option.role_id,
            description
        ));
    }

    Ok(RolePanelPreview {
        title: title.trim().to_owned(),
        content: lines.join("\n"),
    })
}

pub fn validate_title(title: &str) -> Result<()> {
    let title = title.trim();
    if title.is_empty() {
        bail!("role panel title cannot be empty");
    }
    if title.chars().count() > 100 {
        bail!("role panel title must be 100 characters or fewer");
    }
    Ok(())
}

pub fn validate_role_id(role_id: &str) -> Result<()> {
    if role_id.len() < 5 || role_id.len() > 32 || !role_id.chars().all(|ch| ch.is_ascii_digit()) {
        bail!("role_id must be a Discord snowflake");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_panel_preview() {
        let preview = build_panel_preview(
            "Pronouns",
            &[RolePanelOption {
                role_id: "1234567890".to_owned(),
                label: "they/them".to_owned(),
                description: Some("Self assignable".to_owned()),
                emoji: Some("*".to_owned()),
            }],
        )
        .unwrap();

        assert!(preview.content.contains("Role Panel: Pronouns"));
        assert!(preview.content.contains("<@&1234567890>"));
    }

    #[test]
    fn validates_role_ids() {
        assert!(validate_role_id("1234567890").is_ok());
        assert!(validate_role_id("not-a-role").is_err());
    }
}
