use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

pub const MODULE_KEY: &str = "polls";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PollOptionDraft {
    pub label: String,
    pub position: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PollPreview {
    pub question: String,
    pub multiple_choice: bool,
    pub options: Vec<PollOptionDraft>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GiveawayPreview {
    pub prize: String,
    pub winner_count: i32,
}

pub fn validate_question(question: &str) -> Result<()> {
    let question = question.trim();
    if question.is_empty() {
        bail!("poll question cannot be empty");
    }
    if question.chars().count() > 240 {
        bail!("poll question must be 240 characters or fewer");
    }
    Ok(())
}

pub fn validate_poll_options(options: &[PollOptionDraft]) -> Result<()> {
    if options.len() < 2 {
        bail!("polls require at least two options");
    }
    if options.len() > 10 {
        bail!("polls support at most ten options");
    }
    for option in options {
        validate_label("poll option", &option.label)?;
    }
    Ok(())
}

pub fn build_poll_preview(
    question: &str,
    multiple_choice: bool,
    options: Vec<PollOptionDraft>,
) -> Result<PollPreview> {
    validate_question(question)?;
    validate_poll_options(&options)?;
    Ok(PollPreview {
        question: question.trim().to_owned(),
        multiple_choice,
        options,
    })
}

pub fn validate_prize(prize: &str) -> Result<()> {
    validate_label("giveaway prize", prize)
}

pub fn validate_winner_count(winner_count: i32) -> Result<()> {
    if !(1..=100).contains(&winner_count) {
        bail!("giveaway winner count must be between 1 and 100");
    }
    Ok(())
}

pub fn build_giveaway_preview(prize: &str, winner_count: i32) -> Result<GiveawayPreview> {
    validate_prize(prize)?;
    validate_winner_count(winner_count)?;
    Ok(GiveawayPreview {
        prize: prize.trim().to_owned(),
        winner_count,
    })
}

fn validate_label(kind: &str, label: &str) -> Result<()> {
    let label = label.trim();
    if label.is_empty() {
        bail!("{kind} cannot be empty");
    }
    if label.chars().count() > 120 {
        bail!("{kind} must be 120 characters or fewer");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_poll_options() {
        assert!(validate_poll_options(&[
            PollOptionDraft {
                label: "A".to_owned(),
                position: 0,
            },
            PollOptionDraft {
                label: "B".to_owned(),
                position: 1,
            },
        ])
        .is_ok());
        assert!(validate_poll_options(&[]).is_err());
    }

    #[test]
    fn validates_giveaway_winner_count() {
        assert!(validate_winner_count(1).is_ok());
        assert!(validate_winner_count(0).is_err());
    }
}
