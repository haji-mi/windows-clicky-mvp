# Clicky Windows Assistant (Tauri)

Windows 端 Clicky 同类项目，目标是提供：

- 可配置全局热键的语音会话
- 语音转写（STT）
- 屏幕截图 + 多模型 LLM 对话
- 语音播报（TTS）
- `[POINT:x,y:label:screenN]` 坐标指引与光标移动

## 当前状态

已完成 MVP 基础框架：

- Tauri + React + Rust 工程脚手架
- 设置持久化（本地配置）
- 多提供商目录与配置界面
- 会话主流程（录音 -> STT -> 截图 -> LLM -> TTS）
- 热键事件监听与注册
- 坐标解析与光标移动命令

## 依赖环境

- Node.js 18+
- npm 9+
- Rust stable + Cargo
- Windows 10/11

## 运行方式

```bash
npm install
npm run tauri dev
```

前端单独构建：

```bash
npm run build
```

## 配置说明

程序内可配置以下项目：

- 全局热键（例如 `Ctrl+Alt+V`，用户可自行调整）
- LLM / STT / TTS 服务商
- 对应 API Key / Base URL / Model / Voice ID
- 是否启用光标指引
- 是否自动播报 TTS

## 支持的服务商范围（MVP）

### LLM

- Anthropic Claude
- OpenAI
- Google Gemini
- OpenAI Compatible（可接 DeepSeek/Qwen/Moonshot/Zhipu 等兼容接口）

### STT

- OpenAI Whisper
- AssemblyAI（上传 + 轮询）
- Aliyun / Tencent / iFlytek（网关兼容模式）
- Windows Native（预留接口，MVP 暂未实现）

### TTS

- ElevenLabs
- OpenAI TTS
- Aliyun / Tencent / iFlytek（网关兼容模式）
- Windows Native（预留接口，MVP 暂未实现）

## 网关兼容模式说明

国内服务商在 MVP 里采用统一网关模式，约定：

- STT: `POST {base_url}/stt`，返回 `{ "text": "..." }`
- TTS: `POST {base_url}/tts`，返回 `{ "audio_base64": "..." }`

可在后续迭代替换为各家官方签名流程。

## 测试与验证

Rust 测试：

```bash
cd src-tauri
cargo test
```

前端类型与构建检查：

```bash
npm run build
```

## 已知限制

- Windows 原生 STT/TTS 仅完成接口预留，尚未实现底层适配
- 未实现完整流式响应（目前为请求-响应）
- 鼠标移动按绝对坐标执行，暂未加入多显示器复杂坐标修正
- API Key 目前保存在本地配置文件，生产建议改为安全存储或代理
