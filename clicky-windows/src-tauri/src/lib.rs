mod config_store;
mod cursor;
mod models;
mod point_parser;
mod providers;
mod screenshot;

use std::sync::Mutex;

use base64::Engine;
use models::{AppSettings, AssistantTurnRequest, AssistantTurnResponse, CursorPoint, ProviderCatalog};
use reqwest::Client;
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutEvent, ShortcutState};

struct AppState {
    http_client: Client,
    settings: Mutex<AppSettings>,
}

impl AppState {
    fn new() -> Self {
        Self {
            http_client: Client::new(),
            settings: Mutex::new(AppSettings::default()),
        }
    }
}

fn parse_shortcut(shortcut_text: &str) -> Result<Shortcut, String> {
    shortcut_text
        .parse::<Shortcut>()
        .map_err(|error| format!("invalid shortcut format '{shortcut_text}': {error}"))
}

#[tauri::command]
fn get_settings(state: tauri::State<'_, AppState>) -> Result<AppSettings, String> {
    state
        .settings
        .lock()
        .map_err(|_| "failed to lock settings state".to_string())
        .map(|settings| settings.clone())
}

#[tauri::command]
fn update_settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    new_settings: AppSettings,
) -> Result<AppSettings, String> {
    config_store::save_settings(&app, &new_settings).map_err(|error| error.to_string())?;

    let mut lock = state
        .settings
        .lock()
        .map_err(|_| "failed to lock settings state".to_string())?;
    *lock = new_settings.clone();
    Ok(new_settings)
}

#[tauri::command]
fn get_provider_catalog() -> ProviderCatalog {
    config_store::provider_catalog()
}

#[tauri::command]
fn register_global_hotkey(app: tauri::AppHandle, shortcut_text: String) -> Result<(), String> {
    let plugin = app.global_shortcut();
    plugin
        .unregister_all()
        .map_err(|error| format!("failed to clear existing shortcuts: {error}"))?;

    let shortcut = parse_shortcut(&shortcut_text)?;
    let app_clone = app.clone();

    plugin
        .on_shortcut(shortcut, move |_app_handle, _shortcut, event: ShortcutEvent| {
            if event.state() == ShortcutState::Pressed {
                let _ = app_clone.emit("hotkey-pressed", true);
            }
        })
        .map_err(|error| format!("failed to register shortcut: {error}"))
}

#[tauri::command]
fn unregister_global_hotkeys(app: tauri::AppHandle) -> Result<(), String> {
    app.global_shortcut()
        .unregister_all()
        .map_err(|error| format!("failed to unregister shortcuts: {error}"))
}

#[tauri::command]
fn move_cursor_to_point(point: CursorPoint) -> Result<(), String> {
    cursor::move_cursor_to(&point).map_err(|error| error.to_string())
}

#[tauri::command]
async fn run_assistant_turn(
    state: tauri::State<'_, AppState>,
    request: AssistantTurnRequest,
) -> Result<AssistantTurnResponse, String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "failed to lock settings state".to_string())?
        .clone();

    let transcript = providers::stt::transcribe_audio(
        &state.http_client,
        &settings,
        request.audio_base64.as_str(),
        request.mime_type.as_str(),
    )
    .await
    .map_err(|error| error.to_string())?;

    let screenshot_png = screenshot::capture_primary_screen_png().map_err(|error| error.to_string())?;

    let response_text = providers::llm::ask_llm_with_screenshot(
        &state.http_client,
        &settings,
        transcript.as_str(),
        screenshot_png.as_slice(),
        request.extra_prompt.as_str(),
    )
    .await
    .map_err(|error| error.to_string())?;

    let parsed_points = point_parser::parse_point_tags(response_text.as_str());

    let tts_audio_base64 = if settings.auto_play_tts {
        match providers::tts::synthesize_speech(
            &state.http_client,
            &settings,
            parsed_points.cleaned_text.as_str(),
        )
        .await
        {
            Ok(tts_audio) => Some(base64::engine::general_purpose::STANDARD.encode(tts_audio)),
            Err(_) => None,
        }
    } else {
        None
    };

    Ok(AssistantTurnResponse {
        transcript,
        response_text,
        cleaned_response_text: parsed_points.cleaned_text,
        cursor_points: parsed_points.points,
        tts_audio_base64,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let settings = config_store::load_settings_or_default(app.handle()).unwrap_or_default();
            if let Ok(mut state_lock) = app.state::<AppState>().settings.lock() {
                *state_lock = settings.clone();
            }

            let default_shortcut = settings.global_hotkey;
            if let Ok(shortcut) = parse_shortcut(&default_shortcut) {
                let app_handle = app.handle().clone();
                let _ = app
                    .global_shortcut()
                    .on_shortcut(shortcut, move |_app, _shortcut, event: ShortcutEvent| {
                        if event.state() == ShortcutState::Pressed {
                            let _ = app_handle.emit("hotkey-pressed", true);
                        }
                    });
            }

            Ok(())
        })
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            get_provider_catalog,
            register_global_hotkey,
            unregister_global_hotkeys,
            move_cursor_to_point,
            run_assistant_turn
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[allow(dead_code)]
fn _example_shortcut_fallback() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyV)
}
