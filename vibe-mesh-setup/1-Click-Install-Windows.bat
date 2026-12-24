@echo off
chcp 65001 >nul
setlocal
title JubitMind 1-Click Windows Setup

net session >nul 2>&1
if %errorlevel% neq 0 (
  echo Requesting Administrator permission...
  powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
  exit /b
)

echo.
echo JubitMind — Windows engine-room setup
echo This keeps the PC awake, sizes WSL memory, and installs Ubuntu 24.04.
echo.

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\windows-setup.ps1"
set EXITCODE=%ERRORLEVEL%
echo.
if %EXITCODE% neq 0 (
  echo Setup finished with errors. Open AI-SETUP-HELPER-PROMPT.md and paste it into your AI helper.
) else (
  echo Windows side is ready. Next: open Ubuntu 24.04 and run vibe-mesh-setup\scripts\wsl-setup.sh
)
pause
exit /b %EXITCODE%
