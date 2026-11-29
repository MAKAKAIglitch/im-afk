@echo off
setlocal EnableExtensions
cd /d "%~dp0"

rem Keep Cargo downloads, temporary build scripts and installed tools inside this project.
set "IM_AFK_BUILD_ROOT=%~dp0.build"
set "CARGO_HOME=%IM_AFK_BUILD_ROOT%\cargo-home"
set "CARGO_TARGET_DIR=%~dp0src-tauri\target"
set "TEMP=%IM_AFK_BUILD_ROOT%\tmp"
set "TMP=%IM_AFK_BUILD_ROOT%\tmp"
set "TMPDIR=%IM_AFK_BUILD_ROOT%\tmp"
if not exist "%TEMP%" mkdir "%TEMP%"
if not exist "%CARGO_HOME%\bin" mkdir "%CARGO_HOME%\bin"
set "PATH=%CARGO_HOME%\bin;%PATH%"

set "APP=%~dp0src-tauri\target\release\im-afk.exe"

if exist "%APP%" (
  start "" "%APP%"
  exit /b 0
)

where cargo >nul 2>nul
if errorlevel 1 (
  echo [ERROR] Rust Cargo was not found.
  echo Install Rust 1.92+ with the MSVC toolchain from https://rustup.rs/
  exit /b 1
)

cargo tauri --version 2>&1 | findstr /C:"2.13.0" >nul
if errorlevel 1 (
  echo [im-afk] Installing the pinned Tauri CLI 2.13.0 locally...
  cargo install tauri-cli --version 2.13.0 --locked --force --target-dir "%IM_AFK_BUILD_ROOT%\cargo-install-target"
  if errorlevel 1 exit /b 1
)

echo [im-afk] Starting the development build...
cargo tauri dev
if errorlevel 1 (
  echo.
  echo [ERROR] Could not start im-afk.
  pause
  exit /b 1
)
endlocal
