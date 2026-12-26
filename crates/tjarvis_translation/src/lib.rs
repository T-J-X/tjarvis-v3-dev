use anyhow::{bail, Context, Result};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub const MODULE_KEY: &str = "translation";

#[derive(Clone)]
pub struct LibreTranslateClient {
    base_url: String,
    api_key: Option<String>,
    http: reqwest::Client,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderHealth {
    pub provider: String,
    pub status: String,
    pub latency_ms: u128,
    pub supported_languages: Vec<Language>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Language {
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub targets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationResult {
    pub translated_text: String,
}

#[derive(Debug, Deserialize)]
struct LibreTranslateResponse {
    #[serde(rename = "translatedText")]
    translated_text: String,
}

impl LibreTranslateClient {
    pub fn new(base_url: impl Into<String>, api_key: Option<String>) -> Result<Self> {
        let base_url = normalize_base_url(base_url.into())?;
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .context("failed to build LibreTranslate HTTP client")?;

        Ok(Self {
            base_url,
            api_key,
            http,
        })
    }

    pub async fn health(&self) -> ProviderHealth {
        let started = Instant::now();
        match self.languages().await {
            Ok(languages) => ProviderHealth {
                provider: "libretranslate".to_owned(),
                status: "ok".to_owned(),
                latency_ms: started.elapsed().as_millis(),
                supported_languages: languages,
                error: None,
            },
            Err(error) => ProviderHealth {
                provider: "libretranslate".to_owned(),
                status: "blocked".to_owned(),
                latency_ms: started.elapsed().as_millis(),
                supported_languages: Vec::new(),
                error: Some(error.to_string()),
            },
        }
    }

    pub async fn languages(&self) -> Result<Vec<Language>> {
        let response = self
            .http
            .get(format!("{}/languages", self.base_url))
            .send()
            .await
            .context("LibreTranslate /languages request failed")?;

        ensure_success(response.status(), "LibreTranslate /languages")?;
        response
            .json::<Vec<Language>>()
            .await
            .context("LibreTranslate /languages response was not valid JSON")
    }

    pub async fn translate(
        &self,
        source: &str,
        target: &str,
        text: &str,
    ) -> Result<TranslationResult> {
        if text.trim().is_empty() {
            bail!("translation text cannot be empty");
        }

        let mut payload = serde_json::json!({
            "q": text,
            "source": source,
            "target": target,
            "format": "text"
        });

        if let Some(api_key) = &self.api_key {
            payload["api_key"] = serde_json::Value::String(api_key.clone());
        }

        let response = self
            .http
            .post(format!("{}/translate", self.base_url))
            .json(&payload)
            .send()
            .await
            .context("LibreTranslate /translate request failed")?;

        ensure_success(response.status(), "LibreTranslate /translate")?;
        let translated = response
            .json::<LibreTranslateResponse>()
            .await
            .context("LibreTranslate /translate response was not valid JSON")?;

        Ok(TranslationResult {
            translated_text: translated.translated_text,
        })
    }
}

fn normalize_base_url(url: String) -> Result<String> {
    let trimmed = url.trim().trim_end_matches('/').to_owned();
    if trimmed.is_empty() {
        bail!("LibreTranslate URL cannot be empty");
    }
    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        bail!("LibreTranslate URL must start with http:// or https://");
    }
    Ok(trimmed)
}

fn ensure_success(status: StatusCode, operation: &str) -> Result<()> {
    if status.is_success() {
        Ok(())
    } else {
        bail!("{operation} returned HTTP {status}");
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationRoute {
    pub source_channel_id: String,
    pub target_channel_id: String,
    pub source_language: String,
    pub target_language: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationGroupChannel {
    pub channel_id: String,
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationDeliveryPlan {
    pub source_channel_id: String,
    pub target_channel_id: String,
    pub source_language: String,
    pub target_language: String,
    pub dry_run: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageContext {
    pub author_is_tjarvis: bool,
    pub webhook_owned_by_tjarvis: bool,
    pub already_linked: bool,
}

impl MessageContext {
    pub const fn user_message() -> Self {
        Self {
            author_is_tjarvis: false,
            webhook_owned_by_tjarvis: false,
            already_linked: false,
        }
    }
}

pub fn should_ignore_message(context: &MessageContext) -> bool {
    context.author_is_tjarvis || context.webhook_owned_by_tjarvis || context.already_linked
}

pub fn plan_route_delivery(
    route: &TranslationRoute,
    source_channel_id: &str,
    context: &MessageContext,
    dry_run: bool,
) -> Option<TranslationDeliveryPlan> {
    if !route.enabled
        || route.source_channel_id != source_channel_id
        || route.target_channel_id == source_channel_id
        || should_ignore_message(context)
    {
        return None;
    }

    Some(TranslationDeliveryPlan {
        source_channel_id: route.source_channel_id.clone(),
        target_channel_id: route.target_channel_id.clone(),
        source_language: route.source_language.clone(),
        target_language: route.target_language.clone(),
        dry_run,
    })
}

pub fn plan_group_fanout(
    channels: &[TranslationGroupChannel],
    source_channel_id: &str,
    context: &MessageContext,
    dry_run: bool,
) -> Vec<TranslationDeliveryPlan> {
    if should_ignore_message(context) {
        return Vec::new();
    }

    let Some(source) = channels
        .iter()
        .find(|channel| channel.channel_id == source_channel_id)
    else {
        return Vec::new();
    };

    channels
        .iter()
        .filter(|channel| channel.channel_id != source_channel_id)
        .map(|channel| TranslationDeliveryPlan {
            source_channel_id: source.channel_id.clone(),
            target_channel_id: channel.channel_id.clone(),
            source_language: source.language.clone(),
            target_language: channel.language.clone(),
            dry_run,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_delivery_requires_enabled_matching_source() {
        let route = TranslationRoute {
            source_channel_id: "en".to_owned(),
            target_channel_id: "fr".to_owned(),
            source_language: "en".to_owned(),
            target_language: "fr".to_owned(),
            enabled: true,
        };

        let plan =
            plan_route_delivery(&route, "en", &MessageContext::user_message(), true).unwrap();

        assert_eq!(plan.target_channel_id, "fr");
        assert!(plan.dry_run);
        assert!(plan_route_delivery(&route, "de", &MessageContext::user_message(), true).is_none());

        let self_route = TranslationRoute {
            target_channel_id: "en".to_owned(),
            ..route
        };
        assert!(
            plan_route_delivery(&self_route, "en", &MessageContext::user_message(), true).is_none()
        );
    }

    #[test]
    fn group_fanout_excludes_source_channel() {
        let channels = vec![
            TranslationGroupChannel {
                channel_id: "en".to_owned(),
                language: "en".to_owned(),
            },
            TranslationGroupChannel {
                channel_id: "fr".to_owned(),
                language: "fr".to_owned(),
            },
            TranslationGroupChannel {
                channel_id: "de".to_owned(),
                language: "de".to_owned(),
            },
        ];

        let plans = plan_group_fanout(&channels, "en", &MessageContext::user_message(), true);

        assert_eq!(plans.len(), 2);
        assert!(plans.iter().all(|plan| plan.source_channel_id == "en"));
        assert!(plans.iter().all(|plan| plan.target_channel_id != "en"));
    }

    #[test]
    fn loop_prevention_blocks_bot_webhook_and_linked_messages() {
        for context in [
            MessageContext {
                author_is_tjarvis: true,
                ..MessageContext::user_message()
            },
            MessageContext {
                webhook_owned_by_tjarvis: true,
                ..MessageContext::user_message()
            },
            MessageContext {
                already_linked: true,
                ..MessageContext::user_message()
            },
        ] {
            assert!(should_ignore_message(&context));
        }
    }

    #[test]
    fn client_requires_http_url() {
        assert!(LibreTranslateClient::new("http://127.0.0.1:5000/", None).is_ok());
        assert!(LibreTranslateClient::new("libretranslate:5000", None).is_err());
    }
}
