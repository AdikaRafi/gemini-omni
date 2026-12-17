$ErrorActionPreference = "Continue"
$Root = Split-Path -Parent $PSScriptRoot
$Log = Join-Path $Root "logs\swap-restart.log"
function Log($m) {
    $line = "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $m"
    Add-Content -Path $Log -Value $line -Encoding utf8
}

Set-Content -Path $Log -Value "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') === Swap & Restart started ===" -Encoding utf8
Start-Sleep -Seconds 3

$Staged = Join-Path $Root "target-staging\release\gemini-omni.exe"
$Target = Join-Path $Root "target\release\gemini-omni.exe"
$Backup = Join-Path $Root "target\release\gemini-omni.exe.bak"
$StartScript = Join-Path $Root "scripts\start.ps1"

if (-not (Test-Path $Staged)) {
    Log "ERROR: Staged binary missing at $Staged"
    exit 1
}

Log "Stopping live daemon..."
& $StartScript -Stop | Out-String | ForEach-Object { Log $_.Trim() }
Start-Sleep -Seconds 2

$lingering = Get-Process -Name "gemini-omni" -ErrorAction SilentlyContinue
if ($lingering) {
    Log "Stopping lingering gemini-omni PID(s): $(($lingering.Id) -join ', ')"
    $lingering | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 2
}

if (Test-Path $Target) {
    Copy-Item -Path $Target -Destination $Backup -Force
    Log "Backed up old binary to $Backup"
}

$copied = $false
for ($i = 1; $i -le 10; $i++) {
    try {
        Copy-Item -Path $Staged -Destination $Target -Force -ErrorAction Stop
        $copied = $true
        break
    } catch {
        Log "Copy attempt $i failed: $($_.Exception.Message)"
        Start-Sleep -Seconds 1
    }
}
if (-not $copied) {
    Log "ERROR: Failed to copy staged binary to $Target"
    exit 1
}
$fi = Get-Item $Target
Log "Swapped binary successfully ($($fi.Length) bytes)"

Log "Starting updated daemon..."
& $StartScript -Tunnel tailscale -Expose public -HttpsPort 8443 | Out-String | ForEach-Object { Log $_.Trim() }

Start-Sleep -Seconds 3
& $StartScript -Status | Out-String | ForEach-Object { Log $_.Trim() }

Push-Location $Root
try {
    & $Target models sync | Out-String | ForEach-Object { Log $_.Trim() }
} catch {
    Log "models sync note: $($_.Exception.Message)"
} finally {
    Pop-Location
}

Log "=== Swap & Restart finished ==="
