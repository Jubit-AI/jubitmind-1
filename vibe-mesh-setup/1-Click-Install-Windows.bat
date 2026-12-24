@echo off
chcp 65001 >nul
setlocal
title JubitMind 1-Click Windows Setup

set "MODE=check"
if /I "%~1"=="--apply" set "MODE=apply"
if /I "%~1"=="-Apply" set "MODE=apply"
if /I "%~1"=="/apply" set "MODE=apply"
if /I "%~1"=="--check" set "MODE=check"

net session >nul 2>&1
if %errorlevel% neq 0 (
  echo Requesting Administrator permission...
  powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -ArgumentList '%~1' -Verb RunAs"
  exit /b
)

echo.
echo JubitMind — Windows engine-room setup
echo Default is --check (read-only). Pass --apply to write .wslconfig, change power policy, and install Ubuntu 24.04.
echo Mode: %MODE%
echo.

if /I "%MODE%"=="apply" (
  powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\windows-setup.ps1" -Apply
) else (
  powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\windows-setup.ps1" -Check
)
set EXITCODE=%ERRORLEVEL%
echo.
if %EXITCODE% neq 0 (
  echo Setup finished with errors. Open AI-SETUP-HELPER-PROMPT.md and paste it into your AI helper.
) else (
  if /I "%MODE%"=="apply" (
    echo Windows side is ready. Next: open Ubuntu 24.04 and run vibe-mesh-setup\scripts\wsl-setup.sh --apply
  ) else (
    echo Check finished. Re-run as Administrator: 1-Click-Install-Windows.bat --apply
  )
)
pause
exit /b %EXITCODE%
