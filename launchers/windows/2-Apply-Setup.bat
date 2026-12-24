@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"
set "PATH=%~dp0;%PATH%"
title JubitMind 2 - Apply Setup

echo JubitMind Windows / WSL setup
echo =============================
echo This will keep the PC awake on AC power, write %%USERPROFILE%%\.wslconfig,
echo and may install Ubuntu 24.04. Administrator permission is required.
echo.
set /p CONFIRM=Type YES to apply these changes: 
if /I not "%CONFIRM%"=="YES" (
  echo Cancelled. Nothing was changed.
  echo.
  pause
  exit /b 1
)

echo.
if exist "%~dp0vibe-mesh-setup\1-Click-Install-Windows.bat" (
  call "%~dp0vibe-mesh-setup\1-Click-Install-Windows.bat" --apply
) else if exist "%~dp0vibe-mesh-setup\scripts\windows-setup.ps1" (
  powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0vibe-mesh-setup\scripts\windows-setup.ps1" --apply
) else (
  echo vibe-mesh-setup was not found next to this launcher.
  echo.
  pause
  exit /b 1
)

echo.
echo Apply finished. If WSL asked for a reboot, reboot, then open Ubuntu 24.04.
echo Next: double-click 3-Start-JubitMind.bat
echo.
pause
