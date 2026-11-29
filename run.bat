@echo off
setlocal
cd /d "%~dp0"
cargo run --manifest-path "src-tauri\Cargo.toml"
endlocal
