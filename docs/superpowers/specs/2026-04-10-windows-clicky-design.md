# Windows Clicky-Like Assistant Design

## Goal

Build a Windows desktop assistant inspired by Clicky that supports push-to-talk, screen context capture, multi-provider LLM chat, speech-to-text, text-to-speech, and cursor guidance.

## Product Scope

### In Scope

- Windows desktop application built with Tauri + React + Rust.
- System tray app with a compact control panel and settings.
- User-configurable global hotkey for push-to-talk sessions.
- Voice interaction pipeline:
  - Capture microphone audio
  - Transcribe speech via selected STT provider
  - Capture current screen image
  - Send transcript + screenshot to selected LLM provider
  - Speak response via selected TTS provider
- Provider support matrix that includes international and China-focused mainstream APIs.
- Cursor guidance by parsing point tags from model output and moving cursor.

### Out of Scope (MVP)

- Pixel-perfect clone of macOS NSPanel interaction patterns.
- Full real-time streaming STT for every provider in v1.
- Full secure remote secret proxy in first local MVP.
- Enterprise telemetry and cloud account management.

## Architecture

The app uses a hybrid architecture where Rust owns OS integration and orchestration while React handles UX, configuration editing, and session visibility.

1. **Rust Core (Tauri backend)**
   - App lifecycle
   - Global hotkey registration and updates
   - Screen capture and cursor control
   - Session orchestration command endpoints
   - Provider abstraction for LLM/STT/TTS calls
   - Local config persistence

2. **React Frontend**
   - Settings UI for provider credentials and model selection
   - Session control state and activity timeline
   - Transcript/response display
   - Hotkey and provider management

3. **Provider Layer**
   - Unified interfaces for `LlmProvider`, `SttProvider`, `TtsProvider`
   - Per-provider adapter modules
   - Provider-specific payload mapping and response parsing

## Provider Coverage Strategy

### LLM (international + domestic mainstream)

- Anthropic Claude
- OpenAI GPT
- Google Gemini
- OpenAI-compatible domestic providers via configurable base URL and model
  - DeepSeek / Qwen / Moonshot / Zhipu / other OpenAI-compatible endpoints

### STT

- OpenAI Whisper
- AssemblyAI
- Aliyun ASR (gateway/proxy compatible mode)
- Tencent ASR (gateway/proxy compatible mode)
- iFlytek ASR (gateway/proxy compatible mode)
- Windows Native STT (local adapter hook in MVP)

### TTS

- ElevenLabs
- OpenAI TTS
- Aliyun TTS (gateway/proxy compatible mode)
- Tencent TTS (gateway/proxy compatible mode)
- iFlytek TTS (gateway/proxy compatible mode)
- Windows Native TTS (local adapter hook in MVP)

## Data Flow

1. User presses global hotkey (customized by user).
2. Session starts and frontend enters recording state.
3. Audio is captured and posted to selected STT adapter.
4. Backend captures screenshot and packages context.
5. Backend calls selected LLM adapter with transcript + image.
6. Backend receives assistant response and emits UI update.
7. Backend calls selected TTS adapter and plays synthesized audio.
8. Backend parses point tags like `[POINT:x,y:label:screenN]` and moves cursor.

## Error Handling

- Provider-level errors mapped into standardized error enums.
- UI shows provider-specific actionable diagnostics (auth failure, quota, invalid endpoint).
- Session pipeline uses staged failure handling:
  - STT fails: abort session with retry prompt
  - Screenshot fails: continue with transcript-only LLM request
  - TTS fails: keep text response and surface warning
- Invalid point tags are ignored safely.

## Configuration Model

Configuration is persisted locally in JSON under Tauri app config directory and includes:

- Selected providers for LLM/STT/TTS
- API keys and base URLs
- Model IDs / voice IDs
- Global hotkey binding
- Cursor guidance and auto-voice toggles

## Testing Strategy

- Rust unit tests for provider mapping, point parser, and config validation.
- Rust integration tests for session orchestration with mock HTTP server.
- Frontend tests for settings form validation and session state rendering.
- Manual test checklist for Windows-specific OS behavior:
  - Global hotkey works while app not focused
  - Tray lifecycle and autostart behavior
  - Cursor move permissions and coordinate mapping

## Milestones

1. Scaffold Tauri app, core config, and tray shell.
2. Build provider abstraction and implement OpenAI/Anthropic/Gemini + ElevenLabs/OpenAI STT/TTS first.
3. Add domestic provider gateway-compatible adapters.
4. Implement end-to-end session orchestration and cursor pointer tags.
5. Harden UX, add tests, and prepare Windows packaging.
