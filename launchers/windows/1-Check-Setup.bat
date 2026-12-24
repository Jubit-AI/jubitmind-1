@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"
set "PATH=%~dp0;%PATH%"
title JubitMind 1 - Check Setup

echo JubitMind read-only check
echo ========================
echo.

if exist "%~dp0jubit.exe" (
  "%~dp0jubit.exe" doctor
) else (
  echo jubit.exe was not found next to this launcher.
)

echo.
echo Windows / WSL environment check (--check, read-only)
echo ---------------------------------------------------
if exist "%~dp0vibe-mesh-setup\scripts\windows-setup.ps1" (
  powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0vibe-mesh-setup\scripts\windows-setup.ps1" --check
) else (
  echo vibe-mesh-setup\scripts\windows-setup.ps1 was not found.
)

echo.
echo Check finished. Nothing was changed.
echo Next: double-click 2-Apply-Setup.bat if you want to apply Windows / WSL setup.
echo.
pause
