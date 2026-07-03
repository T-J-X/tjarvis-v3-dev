use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MODULE_KEY: &str = "music";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrackPreview {
    pub title: String,
    pub source_url: String,
}

pub fn validate_channel_id(kind: &str, channel_id: &str) -> Result<()> {
    let channel_id = channel_id.trim();
    if channel_id.is_empty() {
        bail!("{kind} channel id cannot be empty");
    }
    if channel_id.len() > 64 {
        bail!("{kind} channel id must be 64 characters or fewer");
    }
    Ok(())
}

pub fn validate_source_url(source_url: &str) -> Result<()> {
    let source_url = source_url.trim();
    if !(source_url.starts_with("https://") || source_url.starts_with("http://")) {
        bail!("music source URL must start with http:// or https://");
    }
    if source_url.len() > 500 {
        bail!("music source URL must be 500 characters or fewer");
    }
    Ok(())
}

pub fn validate_title(title: Option<&str>) -> Result<()> {
    if let Some(title) = title.map(str::trim).filter(|value| !value.is_empty()) {
        if title.chars().count() > 160 {
            bail!("music track title must be 160 characters or fewer");
        }
    }
    Ok(())
}

pub fn validate_duration(duration_seconds: Option<i32>) -> Result<()> {
    if let Some(duration_seconds) = duration_seconds {
        if !(1..=86_400).contains(&duration_seconds) {
            bail!("music track duration must be between 1 and 86400 seconds");
        }
    }
    Ok(())
}

pub fn validate_metadata(metadata: &Value) -> Result<()> {
    if !metadata.is_object() {
        bail!("music metadata must be a JSON object");
    }
    Ok(())
}

pub fn validate_track_status(status: &str) -> Result<()> {
    match status.trim() {
        "queued" | "playing" | "skipped" | "finished" | "failed" => Ok(()),
        _ => bail!("music track status must be queued, playing, skipped, finished, or failed"),
    }
}

pub fn build_track_preview(title: Option<&str>, source_url: &str) -> Result<TrackPreview> {
    validate_source_url(source_url)?;
    validate_title(title)?;
    let title = title
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("Untitled track")
        .to_owned();
    Ok(TrackPreview {
        title,
        source_url: source_url.trim().to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_urls() {
        assert!(validate_source_url("https://example.com/song").is_ok());
        assert!(validate_source_url("ftp://example.com/song").is_err());
    }

    #[test]
    fn validates_track_statuses() {
        assert!(validate_track_status("queued").is_ok());
        assert!(validate_track_status("paused").is_err());
    }

    #[test]
    fn metadata_must_be_object() {
        assert!(validate_metadata(&json!({ "provider": "test" })).is_ok());
        assert!(validate_metadata(&json!([])).is_err());
    }
}
