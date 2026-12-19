@echo off
setlocal
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
cd /d "%~dp0"
cargo build --release -p amber-web --target wasm32-unknown-unknown
if errorlevel 1 exit /b 1
copy /Y "target\wasm32-unknown-unknown\release\amber_web.wasm" "web\amber_web.wasm" >nul
echo Built web\amber_web.wasm! Serve the "web" folder (e.g. python -m http.server -d web 8080).
