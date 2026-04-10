use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LlmProviderKind {
    Anthropic,
    OpenAI,
    Gemini,
    OpenAICompatible,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SttProviderKind {
    OpenAIWhisper,
    AssemblyAI,
    Aliyun,
    Tencent,
    Iflytek,
    WindowsNative,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TtsProviderKind {
    ElevenLabs,
    OpenAI,
    Aliyun,
    Tencent,
    Iflytek,
    WindowsNative,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmSettings {
    pub provider: LlmProviderKind,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SttSettings {
    pub provider: SttProviderKind,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtsSettings {
    pub provider: TtsProviderKind,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub voice_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub llm: LlmSettings,
    pub stt: SttSettings,
    pub tts: TtsSettings,
    pub global_hotkey: String,
    pub enable_cursor_guidance: bool,
    pub auto_play_tts: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            llm: LlmSettings {
                provider: LlmProviderKind::OpenAI,
                api_key: String::new(),
                base_url: "https://api.openai.com/v1".to_string(),
                model: "gpt-4o-mini".to_string(),
            },
            stt: SttSettings {
                provider: SttProviderKind::OpenAIWhisper,
                api_key: String::new(),
                base_url: "https://api.openai.com/v1".to_string(),
                model: "whisper-1".to_string(),
            },
            tts: TtsSettings {
                provider: TtsProviderKind::OpenAI,
                api_key: String::new(),
                base_url: "https://api.openai.com/v1".to_string(),
                model: "gpt-4o-mini-tts".to_string(),
                voice_id: "alloy".to_string(),
            },
            global_hotkey: "Ctrl+Alt+V".to_string(),
            enable_cursor_guidance: true,
            auto_play_tts: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderOption {
    pub id: String,
    pub name: String,
    pub category: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderCatalog {
    pub llm: Vec<ProviderOption>,
    pub stt: Vec<ProviderOption>,
    pub tts: Vec<ProviderOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantTurnRequest {
    pub audio_base64: String,
    pub mime_type: String,
    pub extra_prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorPoint {
    pub x: i32,
    pub y: i32,
    pub label: String,
    pub screen_index: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantTurnResponse {
    pub transcript: String,
    pub response_text: String,
    pub cleaned_response_text: String,
    pub cursor_points: Vec<CursorPoint>,
    pub tts_audio_base64: Option<String>,
}
