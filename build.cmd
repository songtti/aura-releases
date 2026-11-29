@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>nul || (
    echo Cargo was not found. Install Rust for Windows x64 first.
    exit /b 1
)
set "CARGO_TARGET_DIR=%~dp0target"
cargo build --release --offline --bin nara-records
if errorlevel 1 exit /b 1
if not exist release mkdir release
if errorlevel 1 exit /b 1
copy /y "target\release\nara-records.exe" "release\AURA.exe" >nul
if errorlevel 1 exit /b 1
powershell.exe -NoProfile -File "installer\build-setup.ps1" -ApplicationPath "release\AURA.exe" -OutputPath "release\AURA-Setup.exe"
if errorlevel 1 exit /b 1
tar.exe -a -c -f "release\AURA-windows-x64.zip" AGENTS.md README.md LICENSE-XXHASH LICENSE-WEBVIEW2 Cargo.toml Cargo.lock build.rs build.cmd .gitignore .cargo/config.toml src installer -C release AURA-Setup.exe
if errorlevel 1 exit /b 1
echo Release: %~dp0release
