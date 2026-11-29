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

echo.
echo  im-afk - Windows installer builder
echo  ----------------------------------
echo  Project-local build data: %IM_AFK_BUILD_ROOT%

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
  if errorlevel 1 (
    echo [ERROR] Could not install Tauri CLI.
    exit /b 1
  )
)

echo.
echo [im-afk] Building the NSIS installer...
cargo tauri build --bundles nsis --features custom-protocol
if errorlevel 1 (
  echo.
  echo [ERROR] Installer build failed.
  echo Check that Microsoft C++ Build Tools, Windows SDK and NSIS are installed.
  exit /b 1
)

echo.
echo [im-afk] Installer output:
dir /b "%~dp0src-tauri\target\release\bundle\nsis\*.exe"
if errorlevel 1 (
  echo [ERROR] NSIS installer was not found in the bundle output folder.
  exit /b 1
)

echo.
echo [SUCCESS] Installer created in:
echo %~dp0src-tauri\target\release\bundle\nsis\
endlocal
