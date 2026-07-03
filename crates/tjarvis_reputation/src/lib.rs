use anyhow::{bail, Result};
use serde_json::Value;

pub const MODULE_KEY: &str = "reputation";

pub fn validate_reputation_amount(amount: i32) -> Result<()> {
    if amount == 0 {
        bail!("reputation amount cannot be zero");
    }
    if !(-100..=100).contains(&amount) {
        bail!("reputation amount must be between -100 and 100");
    }
    Ok(())
}

pub fn apply_reputation(current: i32, amount: i32) -> i32 {
    current.saturating_add(amount)
}

pub fn validate_currency_amount(amount: i64) -> Result<()> {
    if amount == 0 {
        bail!("economy amount cannot be zero");
    }
    if !(-1_000_000_000..=1_000_000_000).contains(&amount) {
        bail!("economy amount must be between -1000000000 and 1000000000");
    }
    Ok(())
}

pub fn apply_balance(current: i64, amount: i64) -> i64 {
    current.saturating_add(amount).max(0)
}

pub fn validate_shop_item(name: &str, price: i64, config: &Value) -> Result<()> {
    let name = name.trim();
    if name.is_empty() {
        bail!("shop item name cannot be empty");
    }
    if name.chars().count() > 80 {
        bail!("shop item name must be 80 characters or fewer");
    }
    if price < 0 {
        bail!("shop item price cannot be negative");
    }
    if !config.is_object() {
        bail!("shop item config must be a JSON object");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_reputation_amounts() {
        assert!(validate_reputation_amount(1).is_ok());
        assert!(validate_reputation_amount(0).is_err());
    }

    #[test]
    fn clamps_negative_balances() {
        assert_eq!(apply_balance(10, -50), 0);
        assert_eq!(apply_balance(10, 5), 15);
    }

    #[test]
    fn validates_shop_items() {
        assert!(validate_shop_item("Badge", 10, &json!({})).is_ok());
        assert!(validate_shop_item("", 10, &json!({})).is_err());
    }
}
