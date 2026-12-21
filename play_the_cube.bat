@echo off
setlocal
cd /d "%~dp0"
set "EXE=%~dp0target\release\cube-app.exe"
if not exist "%EXE%" (
    echo Build not found at "%EXE%". Run: cargo build --release -p cube-app
    pause
    exit /b 1
)
"%EXE%"
