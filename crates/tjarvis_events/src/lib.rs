use anyhow::{bail, Context, Result};
use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};
use ical::parser::ical::component::IcalEvent;
use ical::IcalParser;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::Cursor;

pub const MODULE_KEY: &str = "events";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventSourceKind {
    Json,
    Ics,
}

impl EventSourceKind {
    pub fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "json" => Ok(Self::Json),
            "ics" | "ical" | "icalendar" => Ok(Self::Ics),
            other => bail!("unsupported event source kind: {other}"),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Ics => "ics",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NormalizedEvent {
    pub external_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: Option<DateTime<Utc>>,
    pub location: Option<String>,
    pub url: Option<String>,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EventAnnouncementPreview {
    pub content: String,
}

pub fn parse_events(kind: EventSourceKind, payload: &str) -> Result<Vec<NormalizedEvent>> {
    match kind {
        EventSourceKind::Json => parse_json_events(payload),
        EventSourceKind::Ics => parse_ics_events(payload),
    }
}

pub fn announcement_preview(event: &NormalizedEvent) -> EventAnnouncementPreview {
    let mut lines = vec![
        format!("Event: {}", event.title),
        format!("When: {}", event.starts_at.to_rfc3339()),
    ];
    if let Some(ends_at) = event.ends_at {
        lines.push(format!("Ends: {}", ends_at.to_rfc3339()));
    }
    if let Some(location) = event.location.as_deref().filter(|value| !value.is_empty()) {
        lines.push(format!("Where: {location}"));
    }
    if let Some(url) = event.url.as_deref().filter(|value| !value.is_empty()) {
        lines.push(format!("Link: {url}"));
    }
    if let Some(description) = event
        .description
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        lines.push(description.chars().take(500).collect());
    }

    EventAnnouncementPreview {
        content: lines.join("\n"),
    }
}

fn parse_json_events(payload: &str) -> Result<Vec<NormalizedEvent>> {
    let value: Value = serde_json::from_str(payload).context("failed to parse JSON event feed")?;
    let events = match &value {
        Value::Array(items) => items,
        Value::Object(map) => map
            .get("events")
            .and_then(Value::as_array)
            .context("JSON event feed must be an array or object with an events array")?,
        _ => bail!("JSON event feed must be an array or object with an events array"),
    };

    events
        .iter()
        .map(|event| {
            let title = string_field(event, &["title", "summary", "name"])
                .context("JSON event is missing title")?;
            let starts_at = string_field(event, &["starts_at", "start", "start_time"])
                .context("JSON event is missing starts_at")?;
            let starts_at = parse_rfc3339(&starts_at)?;
            let ends_at = string_field(event, &["ends_at", "end", "end_time"])
                .map(|value| parse_rfc3339(&value))
                .transpose()?;

            Ok(NormalizedEvent {
                external_id: string_field(event, &["external_id", "id", "uid"]),
                title,
                description: string_field(event, &["description", "details"]),
                starts_at,
                ends_at,
                location: string_field(event, &["location", "where"]),
                url: string_field(event, &["url", "link"]),
                metadata: event.clone(),
            })
        })
        .collect()
}

fn parse_ics_events(payload: &str) -> Result<Vec<NormalizedEvent>> {
    let reader = Cursor::new(payload.as_bytes());
    let parser = IcalParser::new(reader);
    let mut events = Vec::new();

    for calendar in parser {
        let calendar = calendar.context("failed to parse ICS calendar")?;
        for event in calendar.events {
            events.push(normalize_ics_event(&event)?);
        }
    }

    if events.is_empty() {
        bail!("ICS feed did not contain VEVENT entries");
    }
    Ok(events)
}

fn normalize_ics_event(event: &IcalEvent) -> Result<NormalizedEvent> {
    let title = ics_value(event, "SUMMARY").context("ICS event is missing SUMMARY")?;
    let starts_at = ics_value(event, "DTSTART").context("ICS event is missing DTSTART")?;
    let starts_at = parse_ics_datetime(&starts_at)?;
    let ends_at = ics_value(event, "DTEND")
        .map(|value| parse_ics_datetime(&value))
        .transpose()?;

    Ok(NormalizedEvent {
        external_id: ics_value(event, "UID"),
        title,
        description: ics_value(event, "DESCRIPTION"),
        starts_at,
        ends_at,
        location: ics_value(event, "LOCATION"),
        url: ics_value(event, "URL"),
        metadata: serde_json::json!({ "source": "ics" }),
    })
}

fn string_field(event: &Value, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| {
        event
            .get(*name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
    })
}

fn ics_value(event: &IcalEvent, name: &str) -> Option<String> {
    event
        .properties
        .iter()
        .find(|property| property.name.eq_ignore_ascii_case(name))
        .and_then(|property| property.value.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn parse_rfc3339(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .with_context(|| format!("invalid RFC3339 datetime: {value}"))
}

fn parse_ics_datetime(value: &str) -> Result<DateTime<Utc>> {
    if let Ok(value) = DateTime::parse_from_rfc3339(value) {
        return Ok(value.with_timezone(&Utc));
    }
    if let Ok(value) = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%SZ") {
        return Ok(Utc.from_utc_datetime(&value));
    }
    if let Ok(value) = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S") {
        return Ok(Utc.from_utc_datetime(&value));
    }
    if let Ok(value) = NaiveDate::parse_from_str(value, "%Y%m%d") {
        let starts_at = value
            .and_hms_opt(0, 0, 0)
            .context("invalid all-day ICS date")?;
        return Ok(Utc.from_utc_datetime(&starts_at));
    }

    bail!("unsupported ICS datetime: {value}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_event_feed() {
        let events = parse_events(
            EventSourceKind::Json,
            r#"{"events":[{"id":"one","title":"Launch","starts_at":"2026-07-01T12:00:00Z","location":"Discord"}]}"#,
        )
        .unwrap();

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].external_id.as_deref(), Some("one"));
        assert_eq!(events[0].title, "Launch");
        assert_eq!(events[0].location.as_deref(), Some("Discord"));
    }

    #[test]
    fn parses_ics_event_feed() {
        let events = parse_events(
            EventSourceKind::Ics,
            "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:event-1\r\nSUMMARY:Town Hall\r\nDTSTART:20260701T120000Z\r\nDTEND:20260701T130000Z\r\nLOCATION:Discord\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        )
        .unwrap();

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].external_id.as_deref(), Some("event-1"));
        assert_eq!(events[0].title, "Town Hall");
        assert_eq!(
            events[0].ends_at.unwrap().to_rfc3339(),
            "2026-07-01T13:00:00+00:00"
        );
    }

    #[test]
    fn builds_announcement_preview() {
        let event = parse_events(
            EventSourceKind::Json,
            r#"[{"title":"Launch","starts_at":"2026-07-01T12:00:00Z","url":"https://example.com"}]"#,
        )
        .unwrap()
        .remove(0);

        let preview = announcement_preview(&event);
        assert!(preview.content.contains("Event: Launch"));
        assert!(preview.content.contains("Link: https://example.com"));
    }
}
