@echo off
setlocal
cd /d "%~dp0"
cargo run --manifest-path "src-tauri\Cargo.toml" --features custom-protocol
endlocal
