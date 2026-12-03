# im-afk

**Keyboard & mouse recorder / macro player for Windows.**  
Rust-powered input engine with a compact dark interface.

> Status: early development (0.1.0). The first implementation is being assembled; Windows build verification is still required.

- Two separate modes: **Macros** and **Anti-AFK**.
- Macro profiles save playback settings and the current macro together.
- Independent Anti-AFK profiles save movement keys, timing, and mouse settings.
- Load, overwrite, and delete profiles without cloud sync.
- Russian and English interface with automatic system-language detection and a manual override.
- Target-window selection with optional stop-on-focus-loss or automatic focus restoration during playback.
- Focus restoration uses the standard Windows foreground API and respects its focus-lock restrictions; playback stops if Windows refuses the switch.
- Windows Acrylic titlebar with a 75%-transparent dark tint and custom minimize, maximize, drag and safe-close controls.
- Global F7/F8/F9 hotkeys are registered independently of the app window and keep working while it is minimized (while the process is running).

## What it is

im-afk records real keyboard and mouse actions, preserves the time between them, and replays the sequence. It is designed for transparent, user-started automation: recording is visible in the app and controlled by global hotkeys.

### Features

- Record keyboard key-down / key-up events, including held keys and combinations.
- Record mouse movement, buttons, and vertical / horizontal wheel events.
- Preserve event timing and replay at adjustable speed.
- Repeat once, a chosen number of times, or indefinitely.
- Global controls: F7 record, F8 playback, F9 emergency stop.
- Optional automatic stop on physical user keyboard or mouse input, enabled by default and configurable in Playback settings; held synthetic inputs are released before control is returned. The setting is saved between launches.
- Save and load macro files locally as JSON.
- Anti-AFK mode can randomly or sequentially press selected W/A/S/D keys with configurable randomized intervals and press durations.
- Optional mouse movement with configurable interval and maximum relative distance.
- Select a target window for Anti-AFK and optionally send keyboard/mouse-move window messages in the background without stealing focus.
- Background compatibility depends on the target application: games using Raw Input or DirectInput may ignore ordinary window messages.
- Anti-AFK profiles are stored separately from macro profiles; F9 stops both automation modes.
- Macro playback and Anti-AFK cannot run simultaneously.
- Keep the interface responsive while the native Rust engine works in the background.

## Stack

- Rust for the native engine.
- Tauri 2 for the desktop shell.
- Plain HTML, CSS and JavaScript for the interface (no remote frontend dependencies).
- Windows API through the official windows-sys crate.

## Build on Windows

Prerequisites:

1. Windows 10 or Windows 11.
2. Rust 1.92 or newer with the MSVC toolchain.
3. Microsoft C++ Build Tools (MSVC) and the Windows SDK.
4. WebView2 Runtime.

Run `build.bat`. It installs the pinned Tauri CLI 2.13.0 if needed, builds the release application and creates an NSIS installer at:

    src-tauri\target\release\bundle\nsis\

The standalone executable is produced at:

    src-tauri\target\release\im-afk.exe

Run `run.bat` to launch the existing release executable. If it has not been built yet, the script starts the Tauri development build.

The installer build requires Microsoft C++ Build Tools (MSVC), the Windows SDK, WebView2 Runtime, and NSIS.

The repository's Windows Actions workflow supports manual runs and a narrow one-file build trigger. Ordinary source commits to `main` do not start cloud builds.

## Hotkeys

| Key | Action |
| --- | --- |
| F7 | Start / stop recording |
| F8 | Start / stop playback |
| F9 | Emergency stop and release held inputs |

The hotkeys are global while im-afk is running. If another application has already registered one of them, use the controls in the app and check the status message.

## Data and privacy

- Macro files are stored locally in the application's Windows app-data directory, under macros.
- Macro profiles are stored under profiles; Anti-AFK settings and profiles use separate anti-AFK files and folders.
- No account, telemetry, cloud sync, or network connection is required by the app.
- A recording can contain any text typed while recording. Stop recording before entering passwords or other sensitive information.
- Macro playback and Anti-AFK send keyboard and mouse input to the currently focused Windows application. Mouse movement in Anti-AFK moves the real cursor by the configured relative distance.

## License

MIT. See [LICENSE](LICENSE).
