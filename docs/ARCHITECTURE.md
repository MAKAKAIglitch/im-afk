# Architecture

im-afk is a Windows-only desktop application with a local-first architecture.

## Layers

- UI: static HTML, CSS and JavaScript served by Tauri's WebView2.
- Commands/events: Tauri IPC connects buttons and settings to the Rust state.
- Recorder: a dedicated Win32 message-loop thread owns the low-level keyboard and mouse hooks and global hotkeys.
- Playback: a background Rust thread replays timestamped events through Windows input APIs.
- Storage: versioned JSON macro documents in the application data directory.

## Input lifecycle

1. F7 starts or stops recording.
2. The low-level hooks observe key-down/key-up, mouse buttons, wheel and (optionally) pointer movement.
3. Each event is stored with a monotonic timestamp relative to the beginning of the recording.
4. Stopping a recording persists the last session locally.
5. F8 replays the macro at the configured speed and repeat count.
6. F9 stops playback. The playback worker releases every key and mouse button it currently holds.

Injected input is filtered out of the recording hooks to avoid recording the app's own playback. F7/F8/F9 are not included in the macro.

## Data

Macro documents are versioned JSON files. No telemetry or remote service is part of the application.
