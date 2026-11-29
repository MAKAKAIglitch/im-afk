@echo off
setlocal
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
  echo [im-afk] Rust Cargo was not found. Install Rust stable with the MSVC toolchain.
  exit /b 1
)

echo [im-afk] Building release executable...
cargo build --manifest-path "src-tauri\Cargo.toml" --release --features custom-protocol
if errorlevel 1 (
  echo [im-afk] Build failed.
  exit /b 1
)

echo.
echo [im-afk] Build completed:
echo %CD%\src-tauri\target\release\im-afk.exe
endlocal
