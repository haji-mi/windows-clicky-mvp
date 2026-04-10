use reqwest::Client;

use crate::models::{AppSettings, TtsProviderKind};

#[derive(Debug)]
pub enum TtsError {
    Request(reqwest::Error),
    Json(serde_json::Error),
    InvalidResponse(&'static str),
    Unsupported(&'static str),
}

impl std::fmt::Display for TtsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Request(error) => write!(f, "tts request failed: {error}"),
            Self::Json(error) => write!(f, "tts json parse failed: {error}"),
            Self::InvalidResponse(message) => write!(f, "invalid tts response: {message}"),
            Self::Unsupported(message) => write!(f, "unsupported tts mode: {message}"),
        }
    }
}

impl From<reqwest::Error> for TtsError {
    fn from(value: reqwest::Error) -> Self {
        Self::Request(value)
    }
}

impl From<serde_json::Error> for TtsError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

pub async fn synthesize_speech(
    http_client: &Client,
    settings: &AppSettings,
    text: &str,
) -> Result<Vec<u8>, TtsError> {
    match settings.tts.provider {
        TtsProviderKind::ElevenLabs => synthesize_elevenlabs(http_client, settings, text).await,
        TtsProviderKind::OpenAI => synthesize_openai(http_client, settings, text).await,
        TtsProviderKind::Aliyun | TtsProviderKind::Tencent | TtsProviderKind::Iflytek => {
            synthesize_gateway(http_client, settings, text).await
        }
        TtsProviderKind::WindowsNative => Err(TtsError::Unsupported(
            "windows native tts adapter is not implemented in this MVP",
        )),
    }
}

async fn synthesize_openai(
    http_client: &Client,
    settings: &AppSettings,
    text: &str,
) -> Result<Vec<u8>, TtsError> {
    let base_url = settings.tts.base_url.trim_end_matches('/');
    let endpoint = format!("{base_url}/audio/speech");

    let payload = serde_json::json!({
        "model": settings.tts.model,
        "voice": settings.tts.voice_id,
        "input": text,
        "format": "mp3"
    });

    let response = http_client
        .post(endpoint)
        .bearer_auth(settings.tts.api_key.as_str())
        .json(&payload)
        .send()
        .await?
        .error_for_status()?;

    let bytes = response.bytes().await?;
    Ok(bytes.to_vec())
}

async fn synthesize_elevenlabs(
    http_client: &Client,
    settings: &AppSettings,
    text: &str,
) -> Result<Vec<u8>, TtsError> {
    let base_url = settings.tts.base_url.trim_end_matches('/');
    let endpoint = format!("{base_url}/text-to-speech/{}", settings.tts.voice_id);

    let payload = serde_json::json!({
        "text": text,
        "model_id": settings.tts.model,
        "output_format": "mp3_44100_128"
    });

    let response = http_client
        .post(endpoint)
        .header("xi-api-key", settings.tts.api_key.as_str())
        .json(&payload)
        .send()
        .await?
        .error_for_status()?;

    let bytes = response.bytes().await?;
    Ok(bytes.to_vec())
}

async fn synthesize_gateway(
    http_client: &Client,
    settings: &AppSettings,
    text: &str,
) -> Result<Vec<u8>, TtsError> {
    let base_url = settings.tts.base_url.trim_end_matches('/');
    let endpoint = format!("{base_url}/tts");

    let payload = serde_json::json!({
        "text": text,
        "model": settings.tts.model,
        "voice_id": settings.tts.voice_id,
    });

    let response: serde_json::Value = http_client
        .post(endpoint)
        .bearer_auth(settings.tts.api_key.as_str())
        .json(&payload)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let audio_base64 = response
        .get("audio_base64")
        .and_then(|value| value.as_str())
        .ok_or(TtsError::InvalidResponse("missing audio_base64 field"))?;

    base64::Engine::decode(&base64::engine::general_purpose::STANDARD, audio_base64)
        .map_err(|_| TtsError::InvalidResponse("invalid gateway audio_base64"))
}
