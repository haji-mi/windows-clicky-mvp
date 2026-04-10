export type LlmProviderKind =
  | "anthropic"
  | "open_ai"
  | "gemini"
  | "open_ai_compatible";

export type SttProviderKind =
  | "open_ai_whisper"
  | "assembly_ai"
  | "aliyun"
  | "tencent"
  | "iflytek"
  | "windows_native";

export type TtsProviderKind =
  | "eleven_labs"
  | "open_ai"
  | "aliyun"
  | "tencent"
  | "iflytek"
  | "windows_native";

export interface LlmSettings {
  provider: LlmProviderKind;
  api_key: string;
  base_url: string;
  model: string;
}

export interface SttSettings {
  provider: SttProviderKind;
  api_key: string;
  base_url: string;
  model: string;
}

export interface TtsSettings {
  provider: TtsProviderKind;
  api_key: string;
  base_url: string;
  model: string;
  voice_id: string;
}

export interface AppSettings {
  llm: LlmSettings;
  stt: SttSettings;
  tts: TtsSettings;
  global_hotkey: string;
  enable_cursor_guidance: boolean;
  auto_play_tts: boolean;
}

export interface ProviderOption {
  id: string;
  name: string;
  category: string;
  notes: string;
}

export interface ProviderCatalog {
  llm: ProviderOption[];
  stt: ProviderOption[];
  tts: ProviderOption[];
}

export interface AssistantTurnRequest {
  audio_base64: string;
  mime_type: string;
  extra_prompt: string;
}

export interface CursorPoint {
  x: number;
  y: number;
  label: string;
  screen_index: number;
}

export interface AssistantTurnResponse {
  transcript: string;
  response_text: string;
  cleaned_response_text: string;
  cursor_points: CursorPoint[];
  tts_audio_base64: string | null;
}
