use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MODULE_KEY: &str = "tickets";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TicketOpenPreview {
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FormField {
    pub field_key: String,
    pub label: String,
    pub field_kind: String,
    pub required: bool,
    pub position: i32,
}

pub fn validate_name(kind: &str, name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() {
        bail!("{kind} name cannot be empty");
    }
    if name.chars().count() > 80 {
        bail!("{kind} name must be 80 characters or fewer");
    }
    Ok(())
}

pub fn validate_subject(subject: Option<&str>) -> Result<()> {
    let Some(subject) = subject.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(());
    };
    if subject.chars().count() > 160 {
        bail!("ticket subject must be 160 characters or fewer");
    }
    Ok(())
}

pub fn validate_field_key(field_key: &str) -> Result<()> {
    let field_key = field_key.trim();
    if field_key.is_empty() {
        bail!("form field key cannot be empty");
    }
    if field_key.len() > 48 {
        bail!("form field key must be 48 characters or fewer");
    }
    if !field_key
        .chars()
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-')
    {
        bail!("form field key must use lowercase letters, numbers, hyphen, or underscore");
    }
    Ok(())
}

pub fn validate_field_kind(field_kind: &str) -> Result<()> {
    match field_kind.trim() {
        "text" | "paragraph" | "number" | "boolean" => Ok(()),
        _ => bail!("form field kind must be text, paragraph, number, or boolean"),
    }
}

pub fn build_ticket_open_preview(
    category_name: &str,
    opener_user_id: &str,
    subject: Option<&str>,
) -> Result<TicketOpenPreview> {
    validate_name("ticket category", category_name)?;
    validate_subject(subject)?;

    let subject = subject.map(str::trim).filter(|value| !value.is_empty());
    let title = subject
        .map(|value| format!("New ticket: {value}"))
        .unwrap_or_else(|| format!("New {} ticket", category_name.trim()));
    let content = match subject {
        Some(subject) => format!("<@{opener_user_id}> opened a ticket: {subject}"),
        None => format!(
            "<@{opener_user_id}> opened a {} ticket.",
            category_name.trim()
        ),
    };

    Ok(TicketOpenPreview { title, content })
}

pub fn validate_submission(fields: &[FormField], answers: &Value) -> Result<()> {
    let Some(answer_map) = answers.as_object() else {
        bail!("form submission answers must be a JSON object");
    };

    for field in fields {
        validate_field_key(&field.field_key)?;
        validate_field_kind(&field.field_kind)?;
        let answer = answer_map.get(&field.field_key);
        if field.required && answer.is_none_or(Value::is_null) {
            bail!("missing required form answer: {}", field.field_key);
        }
        if let Some(answer) = answer.filter(|value| !value.is_null()) {
            validate_answer_kind(field, answer)?;
        }
    }

    Ok(())
}

fn validate_answer_kind(field: &FormField, answer: &Value) -> Result<()> {
    match field.field_kind.as_str() {
        "text" | "paragraph" if answer.as_str().is_some() => Ok(()),
        "number" if answer.as_f64().is_some() => Ok(()),
        "boolean" if answer.as_bool().is_some() => Ok(()),
        "text" | "paragraph" => bail!("form answer {} must be text", field.field_key),
        "number" => bail!("form answer {} must be a number", field.field_key),
        "boolean" => bail!("form answer {} must be true or false", field.field_key),
        _ => bail!("unsupported form field kind: {}", field.field_kind),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn builds_ticket_open_preview() {
        let preview =
            build_ticket_open_preview("Support", "123", Some("Need help")).expect("preview");

        assert_eq!(preview.title, "New ticket: Need help");
        assert_eq!(preview.content, "<@123> opened a ticket: Need help");
    }

    #[test]
    fn validates_required_submission_fields() {
        let fields = vec![FormField {
            field_key: "topic".to_owned(),
            label: "Topic".to_owned(),
            field_kind: "text".to_owned(),
            required: true,
            position: 0,
        }];

        assert!(validate_submission(&fields, &json!({ "topic": "billing" })).is_ok());
        assert!(validate_submission(&fields, &json!({})).is_err());
    }
}
