use anyhow::{bail, Result};
use serde_json::Value;

pub const MODULE_KEY: &str = "levels";

pub fn validate_xp_amount(amount: i32) -> Result<()> {
    if amount == 0 {
        bail!("xp amount cannot be zero");
    }
    if !(-100_000..=100_000).contains(&amount) {
        bail!("xp amount must be between -100000 and 100000");
    }
    Ok(())
}

pub fn validate_settings(settings: &Value) -> Result<()> {
    if !settings.is_object() {
        bail!("xp settings must be a JSON object");
    }
    Ok(())
}

pub fn validate_level(level: i32) -> Result<()> {
    if !(1..=500).contains(&level) {
        bail!("level must be between 1 and 500");
    }
    Ok(())
}

pub fn apply_xp(current_xp: i64, amount: i32) -> i64 {
    current_xp.saturating_add(i64::from(amount)).max(0)
}

pub fn level_for_xp(xp: i64) -> i32 {
    if xp <= 0 {
        return 0;
    }
    ((xp as f64 / 100.0).sqrt().floor() as i32).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn calculates_levels() {
        assert_eq!(level_for_xp(0), 0);
        assert_eq!(level_for_xp(100), 1);
        assert_eq!(level_for_xp(400), 2);
    }

    #[test]
    fn clamps_negative_awards() {
        assert_eq!(apply_xp(10, -50), 0);
        assert_eq!(apply_xp(10, 25), 35);
    }

    #[test]
    fn settings_must_be_object() {
        assert!(validate_settings(&json!({ "cooldown_seconds": 60 })).is_ok());
        assert!(validate_settings(&json!([])).is_err());
    }
}
