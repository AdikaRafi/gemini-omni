param(
    [string]$SourceDir = (Split-Path -Parent $PSScriptRoot),
    [string]$ProdDir = (Split-Path -Parent $PSScriptRoot),
    [switch]$SkipRestart,
    [switch]$WhatIf
)

$ErrorActionPreference = "Stop"

$srcExe = Join-Path $SourceDir "target\release\gemini-omni.exe"
if (-not (Test-Path $srcExe)) {
    throw "Release binary not found at $srcExe. Run 'cargo build --release' first."
}
if (-not (Test-Path $ProdDir)) {
    throw "Production directory not found at $ProdDir."
}

$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$backupDir = Join-Path (Split-Path -Parent $ProdDir) ("gemini-omni-backup-" + $stamp)

Write-Host "=== Gemini Omni Safe Cut-Over ===" -ForegroundColor Cyan
Write-Host "Source : $SourceDir"
Write-Host "Prod   : $ProdDir"
Write-Host "Backup : $backupDir"

if ($WhatIf) {
    Write-Host "[WhatIf] Would stop prod daemon, back up runtime state + old exe, sync code/web/extension/binary, and restart with Tailscale Funnel (:8443)." -ForegroundColor Yellow
    exit 0
}

# 1. Stop live daemon cleanly (releases lock on gemini-omni.exe & flushes SQLite WAL)
$prodStart = Join-Path $ProdDir "scripts\start.ps1"
if (Test-Path $prodStart) {
    Write-Host "[1/5] Stopping live daemon in $ProdDir..." -ForegroundColor Yellow
    & $prodStart -Stop
}

# 2. Backup critical production state and previous release binary
Write-Host "[2/5] Backing up production state to $backupDir..." -ForegroundColor Yellow
New-Item -ItemType Directory -Path $backupDir -Force | Out-Null
$stateFiles = @(
    "omni.db", "omni.db-wal", "omni.db-shm",
    "config.json", "cookies.json",
    "admin-token.txt", "secret-token.txt",
    "mcp_servers.json", "memory.md", "public-url.txt"
)
foreach ($f in $stateFiles) {
    $fp = Join-Path $ProdDir $f
    if (Test-Path $fp) {
        Copy-Item -Path $fp -Destination (Join-Path $backupDir $f) -Force
    }
}
$oldExe = Join-Path $ProdDir "target\release\gemini-omni.exe"
if (Test-Path $oldExe) {
    Copy-Item -Path $oldExe -Destination (Join-Path $backupDir "gemini-omni.old.exe") -Force
}

# 3. Sync source trees, embedded web assets, Chrome extension v3.0.0, and docs
Write-Host "[3/5] Syncing source, web/, extension/, scripts/, and docs..." -ForegroundColor Yellow
$dirsToSync = @("crates", "src", "web", "extension", "spec", "scripts")
foreach ($d in $dirsToSync) {
    $srcSub = Join-Path $SourceDir $d
    $dstSub = Join-Path $ProdDir $d
    if (Test-Path $srcSub) {
        & robocopy $srcSub $dstSub /MIR /NFL /NDL /NJH /NJS /NC /NS | Out-Null
        if ($LASTEXITCODE -ge 8) {
            throw "robocopy failed for $d with exit code $LASTEXITCODE"
        }
    }
}
$rootFiles = @("Cargo.toml", "Cargo.lock", "README.md", "design.md")
foreach ($rf in $rootFiles) {
    $srcFile = Join-Path $SourceDir $rf
    if (Test-Path $srcFile) {
        Copy-Item -Path $srcFile -Destination (Join-Path $ProdDir $rf) -Force
    }
}

# 4. Copy verified release binary
Write-Host "[4/5] Deploying new release binary..." -ForegroundColor Yellow
$prodReleaseDir = Join-Path $ProdDir "target\release"
New-Item -ItemType Directory -Path $prodReleaseDir -Force | Out-Null
Copy-Item -Path $srcExe -Destination $oldExe -Force

# 5. Restart production daemon with Tailscale Funnel (matching prod config) & verify
if (-not $SkipRestart) {
    Write-Host "[5/5] Starting updated daemon (Tailscale Funnel :8443)..." -ForegroundColor Yellow
    & $prodStart -Tunnel tailscale -Expose public -HttpsPort 8443
    Start-Sleep -Seconds 3
    & $prodStart -Status
    Push-Location $ProdDir
    try {
        & $oldExe doctor --json
    } finally {
        Pop-Location
    }
} else {
    Write-Host "[5/5] Restart skipped (-SkipRestart)." -ForegroundColor Yellow
}

Write-Host "`nCut-over selesai! Jangan lupa klik Reload pada ekstensi 'Gemini Omni Cookie Sync v3.0.0' di chrome://extensions (atau brave://extensions) dan tekan Ctrl+F5 di http://127.0.0.1:8768/." -ForegroundColor Green
