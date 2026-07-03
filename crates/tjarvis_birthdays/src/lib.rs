use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

pub const MODULE_KEY: &str = "birthdays";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BirthdayAnnouncementPreview {
    pub content: String,
}

pub fn validate_birthday(month: i32, day: i32) -> Result<()> {
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 29,
        _ => bail!("birthday month must be between 1 and 12"),
    };
    if !(1..=max_day).contains(&day) {
        bail!("birthday day is invalid for the month");
    }
    Ok(())
}

pub fn validate_timezone(timezone: &str) -> Result<()> {
    let timezone = timezone.trim();
    if timezone.is_empty() {
        bail!("birthday timezone cannot be empty");
    }
    if timezone.len() > 64 {
        bail!("birthday timezone must be 64 characters or fewer");
    }
    Ok(())
}

pub fn validate_privacy(privacy: &str) -> Result<()> {
    match privacy.trim() {
        "public" | "month_day_only" | "hidden" => Ok(()),
        _ => bail!("birthday privacy must be public, month_day_only, or hidden"),
    }
}

pub fn announcement_preview(user_id: &str) -> BirthdayAnnouncementPreview {
    BirthdayAnnouncementPreview {
        content: format!("Happy birthday, <@{user_id}>!"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_calendar_days() {
        assert!(validate_birthday(2, 29).is_ok());
        assert!(validate_birthday(2, 30).is_err());
        assert!(validate_birthday(13, 1).is_err());
    }

    #[test]
    fn builds_preview() {
        let preview = announcement_preview("123");
        assert_eq!(preview.content, "Happy birthday, <@123>!");
    }
}
