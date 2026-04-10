import { useEffect, useMemo, useRef, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

import {
  audioBlobToBase64,
  decodeBase64ToBlob,
  getProviderCatalog,
  getSettings,
  moveCursorToPoint,
  registerGlobalHotkey,
  runAssistantTurn,
  updateSettings,
} from "./api";
import type {
  AppSettings,
  AssistantTurnResponse,
  CursorPoint,
  ProviderCatalog,
  ProviderOption,
} from "./types";
import "./App.css";

type SessionState = "idle" | "recording" | "processing";

const idleAssistantMessage = "按开始录音或全局热键发起一次语音会话。";

function App() {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [providerCatalog, setProviderCatalog] = useState<ProviderCatalog | null>(null);
  const [sessionState, setSessionState] = useState<SessionState>("idle");
  const [statusText, setStatusText] = useState<string>(idleAssistantMessage);
  const [extraPrompt, setExtraPrompt] = useState<string>("请结合我的当前界面给出可执行建议。");
  const [lastResult, setLastResult] = useState<AssistantTurnResponse | null>(null);
  const [errorText, setErrorText] = useState<string>("");

  const mediaRecorderRef = useRef<MediaRecorder | null>(null);
  const recordedChunksRef = useRef<Blob[]>([]);
  const streamRef = useRef<MediaStream | null>(null);
  const unlistenHotkeyRef = useRef<UnlistenFn | null>(null);
  const sessionStateRef = useRef<SessionState>("idle");

  const disableControls = sessionState !== "idle" || settings === null;

  const catalogFallback = useMemo<ProviderCatalog>(
    () => ({
      llm: [],
      stt: [],
      tts: [],
    }),
    [],
  );

  const safeCatalog = providerCatalog ?? catalogFallback;

  useEffect(() => {
    sessionStateRef.current = sessionState;
  }, [sessionState]);

  useEffect(() => {
    void initializeApp();
    return () => {
      void teardownRecordingResources();
      if (unlistenHotkeyRef.current) {
        unlistenHotkeyRef.current();
        unlistenHotkeyRef.current = null;
      }
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  async function initializeApp(): Promise<void> {
    try {
      setStatusText("正在加载设置...");
      const [loadedSettings, loadedCatalog] = await Promise.all([getSettings(), getProviderCatalog()]);

      setSettings(loadedSettings);
      setProviderCatalog(loadedCatalog);
      setStatusText("设置已加载，可以开始会话。");

      await registerHotkeyListener();
      await registerGlobalHotkey(loadedSettings.global_hotkey);
    } catch (error) {
      setErrorText(normalizeError(error));
      setStatusText("初始化失败，请检查配置后重试。");
    }
  }

  async function registerHotkeyListener(): Promise<void> {
    if (unlistenHotkeyRef.current) {
      unlistenHotkeyRef.current();
      unlistenHotkeyRef.current = null;
    }

    unlistenHotkeyRef.current = await listen("hotkey-pressed", async () => {
      if (sessionStateRef.current === "idle") {
        await startRecording();
        return;
      }

      if (sessionStateRef.current === "recording") {
        await stopRecordingAndRunTurn();
      }
    });
  }

  async function onSaveSettings(): Promise<void> {
    if (settings === null) {
      return;
    }

    try {
      setErrorText("");
      setStatusText("正在保存设置...");
      const updatedSettings = await updateSettings(settings);
      setSettings(updatedSettings);
      await registerGlobalHotkey(updatedSettings.global_hotkey);
      setStatusText("设置已保存，热键已更新。");
    } catch (error) {
      setErrorText(normalizeError(error));
      setStatusText("设置保存失败。");
    }
  }

  async function startRecording(): Promise<void> {
    if (sessionState !== "idle") {
      return;
    }

    try {
      setErrorText("");
      setSessionState("recording");
      setStatusText("录音中... 再次触发热键或点击停止来提交语音。");

      recordedChunksRef.current = [];
      streamRef.current = await navigator.mediaDevices.getUserMedia({ audio: true });
      const mediaRecorder = new MediaRecorder(streamRef.current, { mimeType: "audio/webm" });

      mediaRecorder.addEventListener("dataavailable", (event) => {
        if (event.data.size > 0) {
          recordedChunksRef.current.push(event.data);
        }
      });

      mediaRecorderRef.current = mediaRecorder;
      mediaRecorder.start();
    } catch (error) {
      setErrorText(normalizeError(error));
      setSessionState("idle");
      setStatusText("无法开始录音，请确认麦克风权限。");
    }
  }

  async function stopRecordingAndRunTurn(): Promise<void> {
    if (sessionState !== "recording") {
      return;
    }

    const mediaRecorder = mediaRecorderRef.current;
    if (mediaRecorder === null) {
      setSessionState("idle");
      setStatusText(idleAssistantMessage);
      return;
    }

    setSessionState("processing");
    setStatusText("处理中：转写、截图、AI响应、语音合成...");

    const stoppedAudioBlob = await stopRecorderToBlob(mediaRecorder);
    await teardownRecordingResources();

    try {
      const audioBase64 = await audioBlobToBase64(stoppedAudioBlob);
      const response = await runAssistantTurn({
        audio_base64: audioBase64,
        mime_type: "audio/webm",
        extra_prompt: extraPrompt,
      });

      setLastResult(response);
      setStatusText("会话完成。可点击下方坐标点移动光标。");
      await playTtsAudioIfPresent(response);
    } catch (error) {
      setErrorText(normalizeError(error));
      setStatusText("会话执行失败，请检查服务配置和网络。");
    } finally {
      setSessionState("idle");
    }
  }

  async function stopRecorderToBlob(mediaRecorder: MediaRecorder): Promise<Blob> {
    await new Promise<void>((resolve) => {
      mediaRecorder.addEventListener(
        "stop",
        () => {
          resolve();
        },
        { once: true },
      );

      mediaRecorder.stop();
    });

    return new Blob(recordedChunksRef.current, { type: "audio/webm" });
  }

  async function teardownRecordingResources(): Promise<void> {
    if (streamRef.current) {
      for (const track of streamRef.current.getTracks()) {
        track.stop();
      }
      streamRef.current = null;
    }

    mediaRecorderRef.current = null;
    recordedChunksRef.current = [];
  }

  async function playTtsAudioIfPresent(result: AssistantTurnResponse): Promise<void> {
    if (!result.tts_audio_base64) {
      return;
    }

    const audioBlob = decodeBase64ToBlob(result.tts_audio_base64, "audio/mpeg");
    const url = URL.createObjectURL(audioBlob);
    const audio = new Audio(url);
    audio.onended = () => URL.revokeObjectURL(url);
    audio.onerror = () => URL.revokeObjectURL(url);
    await audio.play();
  }

  function updatePartialSettings(patch: Partial<AppSettings>): void {
    setSettings((current) => {
      if (current === null) {
        return current;
      }

      return {
        ...current,
        ...patch,
      };
    });
  }

  function updateNestedProvider<K extends "llm" | "stt" | "tts">(
    providerKey: K,
    patch: Partial<AppSettings[K]>,
  ): void {
    setSettings((current) => {
      if (current === null) {
        return current;
      }

      return {
        ...current,
        [providerKey]: {
          ...current[providerKey],
          ...patch,
        },
      };
    });
  }

  async function onMoveCursor(point: CursorPoint): Promise<void> {
    try {
      await moveCursorToPoint(point);
      setStatusText(`光标已移动到 (${point.x}, ${point.y}) - ${point.label}`);
    } catch (error) {
      setErrorText(normalizeError(error));
    }
  }

  if (settings === null) {
    return (
      <main className="layout-root">
        <section className="panel card">
          <h1 className="panel-title">Windows Clicky Assistant</h1>
          <p className="status">正在初始化...</p>
        </section>
      </main>
    );
  }

  return (
    <main className="layout-root">
      <header className="header-bar">
        <h1>Windows Clicky Assistant</h1>
        <span className={`session-pill ${sessionState}`}>{sessionState.toUpperCase()}</span>
      </header>

      <section className="panel-grid">
        <section className="card session-card">
          <h2>会话控制</h2>
          <p className="status">{statusText}</p>
          {errorText ? <p className="error">{errorText}</p> : null}

          <label className="field">
            <span>附加提示词</span>
            <textarea
              value={extraPrompt}
              onChange={(event) => setExtraPrompt(event.currentTarget.value)}
              rows={4}
            />
          </label>

          <div className="button-row">
            <button type="button" onClick={() => void startRecording()} disabled={disableControls}>
              开始录音
            </button>
            <button
              type="button"
              onClick={() => void stopRecordingAndRunTurn()}
              disabled={sessionState !== "recording"}
            >
              停止并发送
            </button>
          </div>
        </section>

        <section className="card result-card">
          <h2>会话结果</h2>
          <p>
            <strong>转写：</strong>
            {lastResult?.transcript ?? "暂无"}
          </p>
          <p>
            <strong>AI回答：</strong>
            {lastResult?.cleaned_response_text ?? "暂无"}
          </p>

          <div className="point-list">
            {(lastResult?.cursor_points ?? []).map((point) => (
              <button
                type="button"
                key={`${point.x}-${point.y}-${point.label}`}
                onClick={() => void onMoveCursor(point)}
              >
                [{point.screen_index}] {point.label} ({point.x}, {point.y})
              </button>
            ))}
          </div>
        </section>

        <section className="card settings-card">
          <h2>全局设置</h2>
          <label className="field">
            <span>全局热键</span>
            <input
              value={settings.global_hotkey}
              onChange={(event) => updatePartialSettings({ global_hotkey: event.currentTarget.value })}
              placeholder="Ctrl+Alt+V"
            />
          </label>

          <div className="checkbox-row">
            <label>
              <input
                type="checkbox"
                checked={settings.enable_cursor_guidance}
                onChange={(event) =>
                  updatePartialSettings({ enable_cursor_guidance: event.currentTarget.checked })
                }
              />
              启用光标指引
            </label>
            <label>
              <input
                type="checkbox"
                checked={settings.auto_play_tts}
                onChange={(event) => updatePartialSettings({ auto_play_tts: event.currentTarget.checked })}
              />
              自动播放语音
            </label>
          </div>

          <button type="button" onClick={() => void onSaveSettings()} disabled={sessionState !== "idle"}>
            保存设置
          </button>
        </section>

        <ProviderCard
          title="LLM 提供商"
          options={safeCatalog.llm}
          selectedProvider={settings.llm.provider}
          onProviderChange={(provider) =>
            updateNestedProvider("llm", { provider: provider as AppSettings["llm"]["provider"] })
          }
          apiKey={settings.llm.api_key}
          baseUrl={settings.llm.base_url}
          model={settings.llm.model}
          voiceId={null}
          onApiKeyChange={(api_key) => updateNestedProvider("llm", { api_key })}
          onBaseUrlChange={(base_url) => updateNestedProvider("llm", { base_url })}
          onModelChange={(model) => updateNestedProvider("llm", { model })}
          onVoiceIdChange={null}
        />

        <ProviderCard
          title="STT 提供商"
          options={safeCatalog.stt}
          selectedProvider={settings.stt.provider}
          onProviderChange={(provider) =>
            updateNestedProvider("stt", { provider: provider as AppSettings["stt"]["provider"] })
          }
          apiKey={settings.stt.api_key}
          baseUrl={settings.stt.base_url}
          model={settings.stt.model}
          voiceId={null}
          onApiKeyChange={(api_key) => updateNestedProvider("stt", { api_key })}
          onBaseUrlChange={(base_url) => updateNestedProvider("stt", { base_url })}
          onModelChange={(model) => updateNestedProvider("stt", { model })}
          onVoiceIdChange={null}
        />

        <ProviderCard
          title="TTS 提供商"
          options={safeCatalog.tts}
          selectedProvider={settings.tts.provider}
          onProviderChange={(provider) =>
            updateNestedProvider("tts", { provider: provider as AppSettings["tts"]["provider"] })
          }
          apiKey={settings.tts.api_key}
          baseUrl={settings.tts.base_url}
          model={settings.tts.model}
          voiceId={settings.tts.voice_id}
          onApiKeyChange={(api_key) => updateNestedProvider("tts", { api_key })}
          onBaseUrlChange={(base_url) => updateNestedProvider("tts", { base_url })}
          onModelChange={(model) => updateNestedProvider("tts", { model })}
          onVoiceIdChange={(voice_id) => updateNestedProvider("tts", { voice_id })}
        />
      </section>
    </main>
  );
}

interface ProviderCardProps {
  title: string;
  options: ProviderOption[];
  selectedProvider: string;
  onProviderChange: (provider: string) => void;
  apiKey: string;
  baseUrl: string;
  model: string;
  voiceId: string | null;
  onApiKeyChange: (value: string) => void;
  onBaseUrlChange: (value: string) => void;
  onModelChange: (value: string) => void;
  onVoiceIdChange: ((value: string) => void) | null;
}

function ProviderCard(props: ProviderCardProps) {
  const optionValues = props.options.map((option) => ({
    ...option,
    providerValue: parseProviderValue(option.id),
  }));

  return (
    <section className="card provider-card">
      <h2>{props.title}</h2>

      <label className="field">
        <span>服务商</span>
        <select value={props.selectedProvider} onChange={(event) => props.onProviderChange(event.currentTarget.value)}>
          {optionValues.map((option) => (
            <option key={option.id} value={option.providerValue}>
              {option.name}
            </option>
          ))}
        </select>
      </label>

      <label className="field">
        <span>API Key</span>
        <input
          type="password"
          value={props.apiKey}
          onChange={(event) => props.onApiKeyChange(event.currentTarget.value)}
          placeholder="请输入对应服务密钥"
        />
      </label>

      <label className="field">
        <span>Base URL</span>
        <input
          value={props.baseUrl}
          onChange={(event) => props.onBaseUrlChange(event.currentTarget.value)}
          placeholder="https://..."
        />
      </label>

      <label className="field">
        <span>Model</span>
        <input value={props.model} onChange={(event) => props.onModelChange(event.currentTarget.value)} />
      </label>

      {props.onVoiceIdChange ? (
        <label className="field">
          <span>Voice ID</span>
          <input
            value={props.voiceId ?? ""}
            onChange={(event) => props.onVoiceIdChange?.(event.currentTarget.value)}
          />
        </label>
      ) : null}
    </section>
  );
}

function normalizeError(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }

  if (typeof error === "string") {
    return error;
  }

  return "发生未知错误";
}

function parseProviderValue(providerOptionId: string): string {
  if (providerOptionId.startsWith("llm_")) {
    return providerOptionId.slice(4);
  }

  if (providerOptionId.startsWith("stt_")) {
    return providerOptionId.slice(4);
  }

  if (providerOptionId.startsWith("tts_")) {
    return providerOptionId.slice(4);
  }

  return providerOptionId;
}

export default App;
