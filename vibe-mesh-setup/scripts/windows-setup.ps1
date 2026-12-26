# JubitMind Windows engine-room setup.
# Default is -Check (read-only). Pass -Apply to write files or change power / WSL.
# Single-drive safe: only points WSL swap at D:\WSL\swap.vhdx when a D:\ volume exists,
# and backs up any existing %USERPROFILE%\.wslconfig before updating it.
param(
    [switch]$Apply,
    [switch]$Check,
    [string]$VaultRoot = ""
)

$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

# Also accept --apply / --check when launched from the .bat wrapper.
foreach ($arg in $args) {
    if ($arg -eq "--apply" -or $arg -eq "-Apply") { $Apply = $true }
    if ($arg -eq "--check" -or $arg -eq "-Check") { $Check = $true }
}

$doApply = [bool]$Apply
if (-not $doApply) { $Check = $true }

Write-Host ""
Write-Host "JubitMind Windows setup" -ForegroundColor Cyan
Write-Host "-----------------------"
if ($doApply) {
    Write-Host "Mode: apply (writes .wslconfig with .bak backup, power policy, may install Ubuntu)"
} else {
    Write-Host "Mode: check (read-only). Re-run with -Apply or --apply to make changes."
}

$hasDDrive = Test-Path -LiteralPath "D:\"
if ([string]::IsNullOrWhiteSpace($VaultRoot)) {
    if ($hasDDrive) {
        $VaultRoot = "D:\JubitVault"
    } else {
        $VaultRoot = Join-Path $env:LOCALAPPDATA "JubitVault"
    }
}
$cacheRoot = Join-Path $VaultRoot "cache"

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
$swapLine = if ($hasDDrive) { "`r`nswapFile=D:\\WSL\\swap.vhdx" } else { "" }
$desired = @"
# JubitMind engine-room .wslconfig
# autoMemoryReclaim belongs under [experimental], not [wsl2].
# Putting it under [wsl2] triggers: Unknown key 'wsl2.autoMemoryReclaim'

[wsl2]
memory=${wslMem}GB
networkingMode=mirrored${swapLine}

[experimental]
autoMemoryReclaim=gradual
"@

Write-Host ("Physical RAM: {0} GB  ->  WSL memory cap: {1} GB" -f $ramGB, $wslMem)
Write-Host "Target .wslconfig: $wslConfig"
Write-Host "Cache vault: $cacheRoot"
if (-not $hasDDrive) {
    Write-Host "Single-drive mode: no D:\ volume detected; omitting D:\WSL\swap.vhdx so WSL2 boots cleanly."
}
Write-Host ""
Write-Host $desired

if (-not $doApply) {
    if (Test-Path -LiteralPath $wslConfig) {
        $existing = Get-Content -LiteralPath $wslConfig -Raw
        if ($existing -match "autoMemoryReclaim" -and $existing -notmatch "(?m)^\[experimental\]") {
            Write-Host "WARNING: existing .wslconfig mentions autoMemoryReclaim outside [experimental]." -ForegroundColor Yellow
        }
        Write-Host "check: would back up existing .wslconfig to ${wslConfig}.bak and write the template above"
    } else {
        Write-Host "check: would create $wslConfig"
    }
    Write-Host "check: would set AC standby/hibernate timeouts to 0 and disable hibernate"
    Write-Host "check: would run wsl --install -d Ubuntu-24.04"
    if ($hasDDrive) {
        Write-Host "check: would create D:\WSL and $cacheRoot"
    } else {
        Write-Host "check: would create $cacheRoot"
    }
} else {
    Write-Host "Keeping the PC awake on AC power (no sleep, no hibernate)..."
    powercfg /change standby-timeout-ac 0 | Out-Null
    powercfg /change hibernate-timeout-ac 0 | Out-Null
    powercfg /hibernate off | Out-Null

    if ($hasDDrive) {
        New-Item -ItemType Directory -Force -Path "D:\WSL" | Out-Null
    }
    New-Item -ItemType Directory -Force -Path $cacheRoot | Out-Null
    Write-Host "Ensured vault cache folder: $cacheRoot"

    if (Test-Path -LiteralPath $wslConfig) {
        $bak = "${wslConfig}.bak"
        Copy-Item -LiteralPath $wslConfig -Destination $bak -Force
        Write-Host "Backed up previous .wslconfig to $bak"
    }
    Set-Content -LiteralPath $wslConfig -Value $desired -Encoding UTF8
    Write-Host "Wrote $wslConfig"

    Write-Host "Installing Ubuntu 24.04 (safe to re-run)..."
    wsl --install -d Ubuntu-24.04
}

$tailscaleWin = Get-Command tailscale -ErrorAction SilentlyContinue
$tailscaleExe = Join-Path $env:ProgramFiles "Tailscale\tailscale.exe"
if ($tailscaleWin -or (Test-Path -LiteralPath $tailscaleExe)) {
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
if ($doApply) {
    Write-Host "Windows side done. Reboot if WSL asks, then open Ubuntu 24.04."
    Write-Host "Next: bash vibe-mesh-setup/scripts/wsl-setup.sh --apply"
} else {
    Write-Host "Windows check finished. Re-run with --apply to make changes."
}
Write-Host "If Clash, WARP, or a corporate VPN is running, read docs/VPN-AND-NETWORKING.md"
Write-Host "If anything fails, paste AI-SETUP-HELPER-PROMPT.md into your AI helper."
