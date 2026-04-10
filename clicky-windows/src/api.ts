import { invoke } from "@tauri-apps/api/core";

import type {
  AppSettings,
  AssistantTurnRequest,
  AssistantTurnResponse,
  CursorPoint,
  ProviderCatalog,
} from "./types";

export async function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_settings");
}

export async function updateSettings(newSettings: AppSettings): Promise<AppSettings> {
  return invoke<AppSettings>("update_settings", { newSettings });
}

export async function getProviderCatalog(): Promise<ProviderCatalog> {
  return invoke<ProviderCatalog>("get_provider_catalog");
}

export async function registerGlobalHotkey(shortcutText: string): Promise<void> {
  await invoke("register_global_hotkey", { shortcutText });
}

export async function unregisterGlobalHotkeys(): Promise<void> {
  await invoke("unregister_global_hotkeys");
}

export async function runAssistantTurn(
  request: AssistantTurnRequest,
): Promise<AssistantTurnResponse> {
  return invoke<AssistantTurnResponse>("run_assistant_turn", { request });
}

export async function moveCursorToPoint(point: CursorPoint): Promise<void> {
  await invoke("move_cursor_to_point", { point });
}

export function decodeBase64ToBlob(base64: string, mimeType: string): Blob {
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }

  return new Blob([bytes], { type: mimeType });
}

export function audioBlobToBase64(audioBlob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const fileReader = new FileReader();
    fileReader.onerror = () => reject(new Error("failed to convert audio to base64"));
    fileReader.onloadend = () => {
      const result = fileReader.result;
      if (typeof result !== "string") {
        reject(new Error("unsupported FileReader result"));
        return;
      }

      const base64 = result.split(",")[1];
      resolve(base64 ?? "");
    };
    fileReader.readAsDataURL(audioBlob);
  });
}
