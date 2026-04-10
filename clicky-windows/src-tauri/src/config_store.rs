use std::fs;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::models::{
    AppSettings, LlmProviderKind, ProviderCatalog, ProviderOption, SttProviderKind, TtsProviderKind,
};

const SETTINGS_FILE_NAME: &str = "settings.json";

#[derive(Debug)]
pub enum ConfigError {
    ResolvePath,
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ResolvePath => write!(f, "failed to resolve app config path"),
            Self::Io(error) => write!(f, "io error: {error}"),
            Self::Json(error) => write!(f, "json error: {error}"),
        }
    }
}

impl From<std::io::Error> for ConfigError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for ConfigError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

fn settings_path(app_handle: &AppHandle) -> Result<PathBuf, ConfigError> {
    let base_dir = app_handle
        .path()
        .app_config_dir()
        .map_err(|_| ConfigError::ResolvePath)?;

    if !base_dir.exists() {
        fs::create_dir_all(&base_dir)?;
    }

    Ok(base_dir.join(SETTINGS_FILE_NAME))
}

pub fn load_settings_or_default(app_handle: &AppHandle) -> Result<AppSettings, ConfigError> {
    let path = settings_path(app_handle)?;
    if !path.exists() {
        return Ok(AppSettings::default());
    }

    let content = fs::read_to_string(path)?;
    let settings: AppSettings = serde_json::from_str(&content)?;
    Ok(settings)
}

pub fn save_settings(app_handle: &AppHandle, settings: &AppSettings) -> Result<(), ConfigError> {
    let path = settings_path(app_handle)?;
    let content = serde_json::to_string_pretty(settings)?;
    fs::write(path, content)?;
    Ok(())
}

pub fn provider_catalog() -> ProviderCatalog {
    ProviderCatalog {
        llm: vec![
            ProviderOption {
                id: provider_id("llm", &LlmProviderKind::Anthropic),
                name: "Anthropic Claude".to_string(),
                category: "international".to_string(),
                notes: "Claude Sonnet/Opus via Anthropic Messages API".to_string(),
            },
            ProviderOption {
                id: provider_id("llm", &LlmProviderKind::OpenAI),
                name: "OpenAI".to_string(),
                category: "international".to_string(),
                notes: "GPT models via OpenAI Chat Completions".to_string(),
            },
            ProviderOption {
                id: provider_id("llm", &LlmProviderKind::Gemini),
                name: "Google Gemini".to_string(),
                category: "international".to_string(),
                notes: "Gemini generateContent API".to_string(),
            },
            ProviderOption {
                id: provider_id("llm", &LlmProviderKind::OpenAICompatible),
                name: "OpenAI Compatible".to_string(),
                category: "domestic_or_custom".to_string(),
                notes: "DeepSeek/Qwen/Moonshot/Zhipu or any OpenAI-compatible gateway".to_string(),
            },
        ],
        stt: vec![
            ProviderOption {
                id: provider_id("stt", &SttProviderKind::OpenAIWhisper),
                name: "OpenAI Whisper".to_string(),
                category: "international".to_string(),
                notes: "Upload audio to OpenAI transcription endpoint".to_string(),
            },
            ProviderOption {
                id: provider_id("stt", &SttProviderKind::AssemblyAI),
                name: "AssemblyAI".to_string(),
                category: "international".to_string(),
                notes: "Upload + polling transcription mode".to_string(),
            },
            ProviderOption {
                id: provider_id("stt", &SttProviderKind::Aliyun),
                name: "Aliyun ASR".to_string(),
                category: "domestic".to_string(),
                notes: "Gateway-compatible custom STT endpoint".to_string(),
            },
            ProviderOption {
                id: provider_id("stt", &SttProviderKind::Tencent),
                name: "Tencent ASR".to_string(),
                category: "domestic".to_string(),
                notes: "Gateway-compatible custom STT endpoint".to_string(),
            },
            ProviderOption {
                id: provider_id("stt", &SttProviderKind::Iflytek),
                name: "iFlytek ASR".to_string(),
                category: "domestic".to_string(),
                notes: "Gateway-compatible custom STT endpoint".to_string(),
            },
            ProviderOption {
                id: provider_id("stt", &SttProviderKind::WindowsNative),
                name: "Windows Native STT".to_string(),
                category: "local".to_string(),
                notes: "Reserved local adapter hook for system speech recognition".to_string(),
            },
        ],
        tts: vec![
            ProviderOption {
                id: provider_id("tts", &TtsProviderKind::ElevenLabs),
                name: "ElevenLabs".to_string(),
                category: "international".to_string(),
                notes: "High-quality neural speech".to_string(),
            },
            ProviderOption {
                id: provider_id("tts", &TtsProviderKind::OpenAI),
                name: "OpenAI TTS".to_string(),
                category: "international".to_string(),
                notes: "OpenAI speech synthesis".to_string(),
            },
            ProviderOption {
                id: provider_id("tts", &TtsProviderKind::Aliyun),
                name: "Aliyun TTS".to_string(),
                category: "domestic".to_string(),
                notes: "Gateway-compatible custom TTS endpoint".to_string(),
            },
            ProviderOption {
                id: provider_id("tts", &TtsProviderKind::Tencent),
                name: "Tencent TTS".to_string(),
                category: "domestic".to_string(),
                notes: "Gateway-compatible custom TTS endpoint".to_string(),
            },
            ProviderOption {
                id: provider_id("tts", &TtsProviderKind::Iflytek),
                name: "iFlytek TTS".to_string(),
                category: "domestic".to_string(),
                notes: "Gateway-compatible custom TTS endpoint".to_string(),
            },
            ProviderOption {
                id: provider_id("tts", &TtsProviderKind::WindowsNative),
                name: "Windows Native TTS".to_string(),
                category: "local".to_string(),
                notes: "Reserved local adapter hook for system speech synthesis".to_string(),
            },
        ],
    }
}

fn provider_id<T: serde::Serialize>(category: &str, provider_kind: &T) -> String {
    let value = serde_json::to_value(provider_kind).unwrap_or(serde_json::json!("unknown"));
    let kind = value.as_str().unwrap_or("unknown");
    format!("{category}_{kind}")
}

#[cfg(test)]
mod tests {
    use super::provider_catalog;
    use crate::models::AppSettings;

    #[test]
    fn app_settings_round_trip_preserves_selected_providers() {
        let original = AppSettings::default();
        let json = serde_json::to_string(&original).expect("serialize app settings");
        let parsed: AppSettings = serde_json::from_str(&json).expect("deserialize app settings");

        assert_eq!(parsed.llm.provider, original.llm.provider);
        assert_eq!(parsed.stt.provider, original.stt.provider);
        assert_eq!(parsed.tts.provider, original.tts.provider);
    }

    #[test]
    fn provider_catalog_contains_mainstream_coverage() {
        let catalog = provider_catalog();

        assert!(catalog.llm.len() >= 4);
        assert!(catalog.stt.len() >= 6);
        assert!(catalog.tts.len() >= 6);
    }
}
