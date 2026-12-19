@echo off
setlocal
set "EXE=%~dp0target\release\amber-app.exe"
if not exist "%EXE%" (
    echo Build not found at "%EXE%". Run: cargo build --release -p amber-app
    pause
    exit /b 1
)
"%EXE%"
