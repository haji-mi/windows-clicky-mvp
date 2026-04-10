use base64::Engine;
use reqwest::Client;

use crate::models::{AppSettings, LlmProviderKind};

#[derive(Debug)]
pub enum LlmError {
    Request(reqwest::Error),
    Json(serde_json::Error),
    InvalidResponse(&'static str),
}

impl std::fmt::Display for LlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Request(error) => write!(f, "llm request failed: {error}"),
            Self::Json(error) => write!(f, "llm json parse failed: {error}"),
            Self::InvalidResponse(message) => write!(f, "invalid llm response: {message}"),
        }
    }
}

impl From<reqwest::Error> for LlmError {
    fn from(value: reqwest::Error) -> Self {
        Self::Request(value)
    }
}

impl From<serde_json::Error> for LlmError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

pub async fn ask_llm_with_screenshot(
    http_client: &Client,
    settings: &AppSettings,
    transcript: &str,
    screenshot_png: &[u8],
    extra_prompt: &str,
) -> Result<String, LlmError> {
    let screenshot_base64 = base64::engine::general_purpose::STANDARD.encode(screenshot_png);

    match settings.llm.provider {
        LlmProviderKind::Anthropic => {
            ask_anthropic(http_client, settings, transcript, &screenshot_base64, extra_prompt).await
        }
        LlmProviderKind::OpenAI | LlmProviderKind::OpenAICompatible => {
            ask_openai_compatible(
                http_client,
                settings,
                transcript,
                &screenshot_base64,
                extra_prompt,
            )
            .await
        }
        LlmProviderKind::Gemini => {
            ask_gemini(http_client, settings, transcript, &screenshot_base64, extra_prompt).await
        }
    }
}

pub fn extract_openai_text(payload: &serde_json::Value) -> Result<String, LlmError> {
    payload
        .get("choices")
        .and_then(|value| value.as_array())
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .map(|value| value.to_string())
        .ok_or(LlmError::InvalidResponse("missing choices[0].message.content"))
}

async fn ask_openai_compatible(
    http_client: &Client,
    settings: &AppSettings,
    transcript: &str,
    screenshot_base64: &str,
    extra_prompt: &str,
) -> Result<String, LlmError> {
    let base_url = settings.llm.base_url.trim_end_matches('/');
    let endpoint = format!("{base_url}/chat/completions");
    let user_text = format!(
        "User transcript: {transcript}\n\nExtra prompt: {extra_prompt}\n\n"
    );

    let payload = serde_json::json!({
        "model": settings.llm.model,
        "messages": [
            {
                "role": "system",
                "content": "You are a desktop assistant. If needed, include point tags like [POINT:x,y:label:screenN]."
            },
            {
                "role": "user",
                "content": [
                    {
                        "type": "text",
                        "text": user_text
                    },
                    {
                        "type": "image_url",
                        "image_url": {
                            "url": format!("data:image/png;base64,{screenshot_base64}")
                        }
                    }
                ]
            }
        ]
    });

    let response: serde_json::Value = http_client
        .post(endpoint)
        .bearer_auth(settings.llm.api_key.as_str())
        .json(&payload)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    extract_openai_text(&response)
}

async fn ask_anthropic(
    http_client: &Client,
    settings: &AppSettings,
    transcript: &str,
    screenshot_base64: &str,
    extra_prompt: &str,
) -> Result<String, LlmError> {
    let base_url = settings.llm.base_url.trim_end_matches('/');
    let endpoint = format!("{base_url}/messages");
    let text_prompt = format!(
        "User transcript: {transcript}\n\nExtra prompt: {extra_prompt}\n\nUse [POINT:x,y:label:screenN] when guidance is needed."
    );

    let payload = serde_json::json!({
        "model": settings.llm.model,
        "max_tokens": 1200,
        "messages": [
            {
                "role": "user",
                "content": [
                    {
                        "type": "text",
                        "text": text_prompt
                    },
                    {
                        "type": "image",
                        "source": {
                            "type": "base64",
                            "media_type": "image/png",
                            "data": screenshot_base64
                        }
                    }
                ]
            }
        ]
    });

    let response: serde_json::Value = http_client
        .post(endpoint)
        .header("x-api-key", settings.llm.api_key.as_str())
        .header("anthropic-version", "2023-06-01")
        .json(&payload)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    response
        .get("content")
        .and_then(|content| content.as_array())
        .and_then(|content_array| content_array.first())
        .and_then(|entry| entry.get("text"))
        .and_then(|value| value.as_str())
        .map(|value| value.to_string())
        .ok_or(LlmError::InvalidResponse("missing content[0].text"))
}

async fn ask_gemini(
    http_client: &Client,
    settings: &AppSettings,
    transcript: &str,
    screenshot_base64: &str,
    extra_prompt: &str,
) -> Result<String, LlmError> {
    let base_url = settings.llm.base_url.trim_end_matches('/');
    let endpoint = format!(
        "{base_url}/models/{}:generateContent?key={}",
        settings.llm.model, settings.llm.api_key
    );

    let payload = serde_json::json!({
        "contents": [
            {
                "parts": [
                    {
                        "text": format!(
                            "User transcript: {transcript}\n\nExtra prompt: {extra_prompt}\n\nUse [POINT:x,y:label:screenN] when guidance is needed."
                        )
                    },
                    {
                        "inlineData": {
                            "mimeType": "image/png",
                            "data": screenshot_base64
                        }
                    }
                ]
            }
        ]
    });

    let response: serde_json::Value = http_client
        .post(endpoint)
        .json(&payload)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    response
        .get("candidates")
        .and_then(|value| value.as_array())
        .and_then(|candidates| candidates.first())
        .and_then(|candidate| candidate.get("content"))
        .and_then(|content| content.get("parts"))
        .and_then(|parts| parts.as_array())
        .and_then(|parts| parts.first())
        .and_then(|part| part.get("text"))
        .and_then(|text| text.as_str())
        .map(|value| value.to_string())
        .ok_or(LlmError::InvalidResponse(
            "missing candidates[0].content.parts[0].text",
        ))
}

#[cfg(test)]
mod tests {
    use super::extract_openai_text;

    #[test]
    fn extracts_text_from_openai_chat_completion() {
        let payload = serde_json::json!({
            "choices": [
                {
                    "message": {
                        "content": "ok"
                    }
                }
            ]
        });

        assert_eq!(extract_openai_text(&payload).expect("extract text"), "ok");
    }

    #[test]
    fn returns_error_when_openai_text_is_missing() {
        let payload = serde_json::json!({
            "choices": []
        });
        assert!(extract_openai_text(&payload).is_err());
    }
}
