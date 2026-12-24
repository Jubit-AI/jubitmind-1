# JubitMind Windows engine-room setup. Run as Administrator.
$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

Write-Host ""
Write-Host "JubitMind Windows setup" -ForegroundColor Cyan
Write-Host "-----------------------"

Write-Host "Keeping the PC awake on AC power (no sleep, no hibernate)..."
powercfg /change standby-timeout-ac 0 | Out-Null
powercfg /change hibernate-timeout-ac 0 | Out-Null
powercfg /hibernate off | Out-Null

$ramBytes = (Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory
$ramGB = [math]::Round($ramBytes / 1GB)
if ($ramGB -ge 60) {
    $wslMem = 48
} elseif ($ramGB -ge 30) {
    $wslMem = 24
} elseif ($ramGB -ge 15) {
    $wslMem = 10
} else {
    $wslMem = 6
}

$wslConfig = Join-Path $env:USERPROFILE ".wslconfig"
$memoryLine = "memory=${wslMem}GB"
if (Test-Path $wslConfig) {
    $existing = Get-Content -Path $wslConfig -Raw
    if ($existing -match "(?m)^memory\s*=") {
        $updated = [regex]::Replace($existing, "(?m)^memory\s*=.*$", $memoryLine)
    } elseif ($existing -match "(?m)^\[wsl2\]") {
        $updated = $existing.TrimEnd() + "`r`n$memoryLine`r`n"
    } else {
        $updated = $existing.TrimEnd() + "`r`n`r`n[wsl2]`r`n$memoryLine`r`n"
    }
    Set-Content -Path $wslConfig -Value $updated -Encoding UTF8
} else {
    @"
[wsl2]
$memoryLine
"@ | Set-Content -Path $wslConfig -Encoding UTF8
}

Write-Host ("Physical RAM: {0} GB  ->  WSL memory cap: {1} GB" -f $ramGB, $wslMem)
Write-Host "Wrote $wslConfig"

Write-Host "Installing Ubuntu 24.04 (safe to re-run)..."
wsl --install -d Ubuntu-24.04

$tailscaleWin = Get-Command tailscale -ErrorAction SilentlyContinue
$tailscaleExe = Join-Path $env:ProgramFiles "Tailscale\tailscale.exe"
if ($tailscaleWin -or (Test-Path $tailscaleExe)) {
    Write-Host ""
    Write-Host "Tailscale is already installed on this Windows PC." -ForegroundColor Yellow
    Write-Host "Do NOT also run Tailscale inside WSL2. One Tailscale per machine is enough." -ForegroundColor Yellow
    Write-Host "If Ubuntu later asks to install Tailscale, skip 'tailscale up' inside WSL." -ForegroundColor Yellow
} else {
    Write-Host ""
    Write-Host "Tailscale is not on Windows yet. You can install it later from https://tailscale.com/download"
    Write-Host "Pick ONE place for Tailscale: Windows host OR WSL2, never both."
}

Write-Host ""
Write-Host "Windows side done. Reboot if WSL asks, then open Ubuntu 24.04."
Write-Host "If anything fails, paste AI-SETUP-HELPER-PROMPT.md into your AI helper."
