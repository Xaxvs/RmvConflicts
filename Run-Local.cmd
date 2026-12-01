@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "RMVCONFLICTS_API_URL=http://localhost:8080"
cargo run --locked --manifest-path "frontend\Cargo.toml"
if errorlevel 1 pause
