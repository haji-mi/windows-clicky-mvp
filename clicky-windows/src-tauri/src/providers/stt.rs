use std::time::Duration;

use base64::Engine;
use reqwest::{multipart, Client};
use tokio::time::sleep;

use crate::models::{AppSettings, SttProviderKind};

#[derive(Debug)]
pub enum SttError {
    Decode(base64::DecodeError),
    Request(reqwest::Error),
    Json(serde_json::Error),
    InvalidResponse(&'static str),
    Unsupported(&'static str),
}

impl std::fmt::Display for SttError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Decode(error) => write!(f, "failed to decode audio: {error}"),
            Self::Request(error) => write!(f, "stt request failed: {error}"),
            Self::Json(error) => write!(f, "stt json parse failed: {error}"),
            Self::InvalidResponse(message) => write!(f, "invalid stt response: {message}"),
            Self::Unsupported(message) => write!(f, "unsupported stt mode: {message}"),
        }
    }
}

impl From<base64::DecodeError> for SttError {
    fn from(value: base64::DecodeError) -> Self {
        Self::Decode(value)
    }
}

impl From<reqwest::Error> for SttError {
    fn from(value: reqwest::Error) -> Self {
        Self::Request(value)
    }
}

impl From<serde_json::Error> for SttError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

pub async fn transcribe_audio(
    http_client: &Client,
    settings: &AppSettings,
    audio_base64: &str,
    mime_type: &str,
) -> Result<String, SttError> {
    let audio_bytes = base64::engine::general_purpose::STANDARD.decode(audio_base64)?;

    match settings.stt.provider {
        SttProviderKind::OpenAIWhisper => {
            transcribe_openai_whisper(http_client, settings, &audio_bytes, mime_type).await
        }
        SttProviderKind::AssemblyAI => transcribe_assemblyai(http_client, settings, &audio_bytes).await,
        SttProviderKind::Aliyun | SttProviderKind::Tencent | SttProviderKind::Iflytek => {
            transcribe_gateway(http_client, settings, &audio_bytes, mime_type).await
        }
        SttProviderKind::WindowsNative => Err(SttError::Unsupported(
            "windows native stt adapter is not implemented in this MVP",
        )),
    }
}

async fn transcribe_openai_whisper(
    http_client: &Client,
    settings: &AppSettings,
    audio_bytes: &[u8],
    mime_type: &str,
) -> Result<String, SttError> {
    let base_url = settings.stt.base_url.trim_end_matches('/');
    let endpoint = format!("{base_url}/audio/transcriptions");

    let part = multipart::Part::bytes(audio_bytes.to_vec())
        .file_name("speech.webm")
        .mime_str(mime_type)
        .map_err(|_| SttError::InvalidResponse("invalid audio mime type"))?;

    let form = multipart::Form::new()
        .part("file", part)
        .text("model", settings.stt.model.clone());

    let response = http_client
        .post(endpoint)
        .bearer_auth(settings.stt.api_key.as_str())
        .multipart(form)
        .send()
        .await?
        .error_for_status()?;

    let json_value: serde_json::Value = response.json().await?;
    let transcript = json_value
        .get("text")
        .and_then(|value| value.as_str())
        .ok_or(SttError::InvalidResponse("missing text field"))?;

    Ok(transcript.to_string())
}

async fn transcribe_assemblyai(
    http_client: &Client,
    settings: &AppSettings,
    audio_bytes: &[u8],
) -> Result<String, SttError> {
    let base_url = settings.stt.base_url.trim_end_matches('/');
    let upload_endpoint = format!("{base_url}/v2/upload");

    let upload_response: serde_json::Value = http_client
        .post(upload_endpoint)
        .header("authorization", settings.stt.api_key.as_str())
        .body(audio_bytes.to_vec())
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let upload_url = upload_response
        .get("upload_url")
        .and_then(|value| value.as_str())
        .ok_or(SttError::InvalidResponse("missing upload_url"))?;

    let transcript_endpoint = format!("{base_url}/v2/transcript");
    let create_payload = serde_json::json!({
        "audio_url": upload_url,
    });

    let create_response: serde_json::Value = http_client
        .post(transcript_endpoint)
        .header("authorization", settings.stt.api_key.as_str())
        .json(&create_payload)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let transcript_id = create_response
        .get("id")
        .and_then(|value| value.as_str())
        .ok_or(SttError::InvalidResponse("missing transcript id"))?;

    let poll_endpoint = format!("{base_url}/v2/transcript/{transcript_id}");
    for _ in 0..20 {
        let poll_response: serde_json::Value = http_client
            .get(poll_endpoint.as_str())
            .header("authorization", settings.stt.api_key.as_str())
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let status = poll_response
            .get("status")
            .and_then(|value| value.as_str())
            .unwrap_or("unknown");

        if status == "completed" {
            let text = poll_response
                .get("text")
                .and_then(|value| value.as_str())
                .ok_or(SttError::InvalidResponse("missing completed transcript text"))?;
            return Ok(text.to_string());
        }

        if status == "error" {
            return Err(SttError::InvalidResponse(
                "assemblyai transcript returned error status",
            ));
        }

        sleep(Duration::from_millis(800)).await;
    }

    Err(SttError::InvalidResponse(
        "assemblyai transcript timed out before completion",
    ))
}

async fn transcribe_gateway(
    http_client: &Client,
    settings: &AppSettings,
    audio_bytes: &[u8],
    mime_type: &str,
) -> Result<String, SttError> {
    let base_url = settings.stt.base_url.trim_end_matches('/');
    let endpoint = format!("{base_url}/stt");

    let payload = serde_json::json!({
        "audio_base64": base64::engine::general_purpose::STANDARD.encode(audio_bytes),
        "mime_type": mime_type,
        "model": settings.stt.model,
    });

    let response: serde_json::Value = http_client
        .post(endpoint)
        .bearer_auth(settings.stt.api_key.as_str())
        .json(&payload)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let transcript = response
        .get("text")
        .and_then(|value| value.as_str())
        .ok_or(SttError::InvalidResponse("missing text field"))?;

    Ok(transcript.to_string())
}
