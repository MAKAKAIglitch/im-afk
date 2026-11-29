@echo off
setlocal EnableExtensions
cd /d "%~dp0"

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
  echo [im-afk] Installing the pinned Tauri CLI 2.13.0...
  cargo install tauri-cli --version 2.13.0 --locked --force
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
