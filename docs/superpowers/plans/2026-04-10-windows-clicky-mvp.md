# Windows Clicky-Like Assistant Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a runnable Windows Tauri app that follows Clicky's interaction model: configurable hotkey voice capture, screenshot-aware AI response, TTS playback, and point-tag cursor guidance with multi-provider configuration.

**Architecture:** Rust owns system integration and AI orchestration (config persistence, screenshot, cursor, provider adapters) while React owns settings/session UX and microphone capture. The backend exposes a typed command API consumed by the frontend. Provider adapters are isolated per capability (LLM/STT/TTS) behind common request/response models.

**Tech Stack:** Tauri v2, Rust (reqwest/serde/regex), React + TypeScript + Vite, tauri global shortcut plugin, browser MediaRecorder API.

---

### Task 1: Define shared domain models and parser primitives

**Files:**
- Create: `clicky-windows/src-tauri/src/models.rs`
- Create: `clicky-windows/src-tauri/src/point_parser.rs`
- Test: `clicky-windows/src-tauri/src/point_parser.rs` (unit tests inline)

- [ ] **Step 1: Write failing parser tests**

```rust
#[test]
fn parses_point_tags_and_strips_from_text() {
    let input = "Click [POINT:100,200:Save:screen1] now";
    let parsed = parse_point_tags(input);
    assert_eq!(parsed.points.len(), 1);
    assert_eq!(parsed.cleaned_text, "Click now");
}
```

- [ ] **Step 2: Run test to verify RED**

Run: `cargo test point_parser::tests::parses_point_tags_and_strips_from_text`
Expected: FAIL with unresolved function or wrong parse output.

- [ ] **Step 3: Implement parser and domain model types**

```rust
pub struct ParsedPointTags {
    pub cleaned_text: String,
    pub points: Vec<CursorPoint>,
}

pub fn parse_point_tags(text: &str) -> ParsedPointTags {
    // regex extraction + cleaned text normalization
}
```

- [ ] **Step 4: Run tests to verify GREEN**

Run: `cargo test point_parser`
Expected: PASS.


### Task 2: Build settings persistence and provider catalog

**Files:**
- Create: `clicky-windows/src-tauri/src/config_store.rs`
- Modify: `clicky-windows/src-tauri/src/models.rs`
- Modify: `clicky-windows/src-tauri/src/lib.rs`
- Test: `clicky-windows/src-tauri/src/config_store.rs` (unit tests inline)

- [ ] **Step 1: Write failing settings serialization tests**

```rust
#[test]
fn app_settings_round_trip_preserves_selected_providers() {
    let original = AppSettings::default();
    let json = serde_json::to_string(&original).unwrap();
    let parsed: AppSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.selected_llm, original.selected_llm);
}
```

- [ ] **Step 2: Run RED verification**

Run: `cargo test config_store`
Expected: FAIL until storage helpers are implemented.

- [ ] **Step 3: Implement config read/write and catalog command**

```rust
pub fn load_settings_or_default(app: &AppHandle) -> Result<AppSettings, AppError>
pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), AppError>
pub fn provider_catalog() -> ProviderCatalog
```

- [ ] **Step 4: Run GREEN verification**

Run: `cargo test config_store`
Expected: PASS.


### Task 3: Implement provider adapters and assistant orchestration

**Files:**
- Create: `clicky-windows/src-tauri/src/providers/mod.rs`
- Create: `clicky-windows/src-tauri/src/providers/llm.rs`
- Create: `clicky-windows/src-tauri/src/providers/stt.rs`
- Create: `clicky-windows/src-tauri/src/providers/tts.rs`
- Create: `clicky-windows/src-tauri/src/screenshot.rs`
- Create: `clicky-windows/src-tauri/src/cursor.rs`
- Modify: `clicky-windows/src-tauri/src/lib.rs`
- Test: `clicky-windows/src-tauri/src/providers/llm.rs` and `clicky-windows/src-tauri/src/providers/stt.rs`

- [ ] **Step 1: Write failing tests for response parsing and base64 decoding**

```rust
#[test]
fn extracts_text_from_openai_chat_completion() {
    let payload = serde_json::json!({"choices":[{"message":{"content":"ok"}}]});
    assert_eq!(extract_openai_text(&payload).unwrap(), "ok");
}
```

- [ ] **Step 2: Run RED verification**

Run: `cargo test providers`
Expected: FAIL until adapter helpers exist.

- [ ] **Step 3: Implement orchestration command**

```rust
#[tauri::command]
async fn run_assistant_turn(
    app: tauri::AppHandle,
    request: AssistantTurnRequest,
) -> Result<AssistantTurnResponse, String>
```

- [ ] **Step 4: Implement adapter coverage**

- LLM: Claude, OpenAI-compatible (OpenAI/DeepSeek/Qwen/Moonshot/Zhipu), Gemini
- STT: OpenAI Whisper, AssemblyAI upload+poll, generic gateway for domestic providers
- TTS: ElevenLabs, OpenAI, generic gateway for domestic providers

- [ ] **Step 5: Run GREEN verification**

Run: `cargo test providers && cargo check`
Expected: PASS.


### Task 4: Build React control panel, session UX, and hotkey integration

**Files:**
- Create: `clicky-windows/src/types.ts`
- Create: `clicky-windows/src/api.ts`
- Modify: `clicky-windows/src/App.tsx`
- Modify: `clicky-windows/src/App.css`
- Modify: `clicky-windows/src/main.tsx`
- Test: `clicky-windows/src/App.tsx` (manual verification for this MVP)

- [ ] **Step 1: Write failing interaction checklist**

- Settings load on boot
- Provider select and credentials save
- Hotkey register/update
- Start/stop voice capture via hotkey and button
- Transcript + AI response render
- Point entries clickable and call cursor command

- [ ] **Step 2: Implement typed frontend API client**

```ts
export async function runAssistantTurn(request: AssistantTurnRequest): Promise<AssistantTurnResponse>
```

- [ ] **Step 3: Implement UI sections**

- Session panel
- Transcript/response timeline
- Cursor points list
- Provider configuration forms (LLM/STT/TTS)
- Hotkey configuration panel

- [ ] **Step 4: Implement microphone recording flow**

- `navigator.mediaDevices.getUserMedia`
- `MediaRecorder` capture to base64
- Submit audio to backend `run_assistant_turn`

- [ ] **Step 5: Run GREEN verification**

Run: `npm run build`
Expected: PASS.


### Task 5: Wire plugins, permissions, and packaging metadata

**Files:**
- Modify: `clicky-windows/package.json`
- Modify: `clicky-windows/src-tauri/Cargo.toml`
- Modify: `clicky-windows/src-tauri/src/lib.rs`
- Modify: `clicky-windows/src-tauri/tauri.conf.json`
- Modify: `clicky-windows/src-tauri/capabilities/default.json`

- [ ] **Step 1: Add global shortcut plugin dependencies**

Run: `npm install @tauri-apps/plugin-global-shortcut`

- [ ] **Step 2: Register plugin in Rust builder and capability permissions**

```json
"permissions": ["core:default", "global-shortcut:default", "opener:default"]
```

- [ ] **Step 3: Verify packaging metadata**

- Window title and product name updated to project identity
- Security defaults remain non-breaking for MVP


### Task 6: Verification and developer documentation

**Files:**
- Modify: `clicky-windows/README.md`

- [ ] **Step 1: Document setup and provider onboarding**

- Rust + Node prerequisites
- Run commands (`npm install`, `npm run tauri dev`)
- Provider credential configuration guide
- Known limitations (gateway mode providers, Windows native STT/TTS placeholder)

- [ ] **Step 2: Run end-to-end verification commands**

Run: `cargo test` (in `src-tauri`)
Expected: PASS

Run: `npm run build`
Expected: PASS

Run: `npm run tauri build -- --help`
Expected: command available / no toolchain crash
