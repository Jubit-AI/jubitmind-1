@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"
set "PATH=%~dp0;%PATH%"
title JubitMind 3 - Start JubitMind

echo JubitMind cockpit
echo =================
echo.

if not exist "%~dp0jubit.exe" (
  echo jubit.exe was not found next to this launcher.
  echo.
  pause
  exit /b 1
)

if not exist "%CD%\vibe.toml" (
  echo No vibe.toml in this folder yet. Running jubit init...
  "%~dp0jubit.exe" init
  echo.
)

echo Starting jubit up. The local URL, Tailscale URL, and QR code print below.
echo Leave this window open. Press Ctrl+C to stop the cockpit.
echo.
"%~dp0jubit.exe" up
echo.
echo JubitMind stopped.
pause
