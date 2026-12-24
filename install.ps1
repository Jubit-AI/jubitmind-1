# One-line install:
#   irm https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.ps1 | iex
# Dry run:
#   powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -Check
# Pin a version:
#   powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -Version v1.3.0
[CmdletBinding()]
param(
    [string]$Version = "",
    [switch]$Check
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = "M1zwell/jubitmind"
$Target = "x86_64-pc-windows-msvc"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\JubitMind"
$Headers = @{
    "User-Agent" = "jubit-install"
    "Accept"     = "application/vnd.github+json"
}

function Get-ReleaseTag {
    param([string]$Requested)
    if ($Requested) {
        if ($Requested -notmatch '^v') {
            return "v$Requested"
        }
        return $Requested
    }
    $latest = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers $Headers
    if (-not $latest.tag_name) {
        throw "Could not resolve the latest GitHub Release for $Repo."
    }
    return [string]$latest.tag_name
}

function Get-Sha256Expected {
    param([string]$Text)
    $line = ($Text -split "`r?`n" | Where-Object { $_.Trim() } | Select-Object -First 1)
    if (-not $line) {
        throw "Checksum file was empty."
    }
    return ($line.Trim() -split '\s+')[0].ToLowerInvariant()
}

$tag = Get-ReleaseTag -Requested $Version
$name = "jubit-$tag-$Target"
$zipName = "$name.zip"
$zipUrl = "https://github.com/$Repo/releases/download/$tag/$zipName"
$shaUrl = "$zipUrl.sha256"

Write-Host "JubitMind Windows installer"
Write-Host "Release:  $tag"
Write-Host "Asset:    $zipName"
Write-Host "Install:  $InstallDir"
Write-Host "Download: $zipUrl"

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (-not $userPath) { $userPath = "" }
$pathHasInstall = ($userPath -split ';' | Where-Object { $_ -and ($_.TrimEnd('\') -ieq $InstallDir.TrimEnd('\')) }).Count -gt 0

if ($Check) {
    Write-Host "Mode:     check (dry run, nothing will be downloaded or written)"
    if ($pathHasInstall) {
        Write-Host "PATH:     User PATH already contains $InstallDir"
    } else {
        Write-Host "PATH:     would add $InstallDir to the User PATH"
    }
    Write-Host "Next:     jubit doctor"
    Write-Host "          jubit init"
    Write-Host "          jubit up"
    return
}

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("jubit-install-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
try {
    $zipPath = Join-Path $tmp $zipName
    $shaPath = Join-Path $tmp "$zipName.sha256"
    Invoke-WebRequest -Uri $zipUrl -OutFile $zipPath -Headers $Headers -UseBasicParsing
    Invoke-WebRequest -Uri $shaUrl -OutFile $shaPath -Headers $Headers -UseBasicParsing

    $expected = Get-Sha256Expected -Text (Get-Content -Path $shaPath -Raw)
    $actual = (Get-FileHash -Path $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($expected -ne $actual) {
        throw "checksum mismatch for $zipName (expected $expected, got $actual)"
    }
    Write-Host "Checksum: OK ($actual)"

    $extract = Join-Path $tmp "extract"
    Expand-Archive -Path $zipPath -DestinationPath $extract -Force
    $payload = $extract
    $nested = Join-Path $extract $name
    if (Test-Path (Join-Path $nested "jubit.exe")) {
        $payload = $nested
    } elseif (-not (Test-Path (Join-Path $extract "jubit.exe"))) {
        $found = Get-ChildItem -Path $extract -Filter "jubit.exe" -Recurse | Select-Object -First 1
        if (-not $found) {
            throw "jubit.exe was not found in $zipName"
        }
        $payload = $found.Directory.FullName
    }

    if (Test-Path $InstallDir) {
        Remove-Item -Path $InstallDir -Recurse -Force
    }
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -Path (Join-Path $payload "*") -Destination $InstallDir -Recurse -Force

    if (-not $pathHasInstall) {
        $nextPath = if ($userPath.Trim()) { "$userPath;$InstallDir" } else { $InstallDir }
        [Environment]::SetEnvironmentVariable("Path", $nextPath, "User")
        Write-Host "PATH:     added $InstallDir to the User PATH"
    } else {
        Write-Host "PATH:     User PATH already contains $InstallDir"
    }
    if (-not (($env:Path -split ';') | Where-Object { $_.TrimEnd('\') -ieq $InstallDir.TrimEnd('\') })) {
        $env:Path = "$InstallDir;$env:Path"
    }

    Write-Host ""
    Write-Host "Installed $InstallDir\jubit.exe from GitHub Release $tag"
    Write-Host "Open a new terminal, then run:"
    Write-Host "  jubit doctor"
    Write-Host "  jubit init"
    Write-Host "  jubit up"
    Write-Host "Or double-click 1-Check-Setup.bat, 2-Apply-Setup.bat, then 3-Start-JubitMind.bat in:"
    Write-Host "  $InstallDir"
}
finally {
    if (Test-Path $tmp) {
        Remove-Item -Path $tmp -Recurse -Force -ErrorAction SilentlyContinue
    }
}
