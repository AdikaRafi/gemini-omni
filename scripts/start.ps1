param(
    [switch]$Stop,
    [switch]$Status,
    [string]$DataDir = "",
    [int]$GatewayPort = 8081,
    [int]$McpPort = 8767,
    [int]$AdminPort = 8768,
    [ValidateSet("", "tailscale", "cloudflare", "none")]
    [string]$Tunnel = "",
    [ValidateSet("", "private", "public")]
    [string]$Expose = "",
    [int]$HttpsPort = 0
)

$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
if (-not $DataDir) { $DataDir = $Root }
$ExeCandidates = @(
    (Join-Path $Root "gemini-omni.exe"),
    (Join-Path $Root "target\release\gemini-omni.exe")
)
$Exe = $ExeCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
$PidFile = Join-Path $DataDir "omni.pid"
$UrlFile = Join-Path $DataDir "public-url.txt"
$TokFile = Join-Path $DataDir "secret-token.txt"
$AdminTokFile = Join-Path $DataDir "admin-token.txt"

if ($Status) {
    if (Test-Path $PidFile) {
        $p = (Get-Content $PidFile -Raw).Trim()
        $proc = Get-Process -Id $p -ErrorAction SilentlyContinue
        if ($proc) {
            Write-Output "gemini-omni running (PID=$p, RSS=$([math]::Round($proc.WorkingSet64/1MB,2)) MB)"
            try {
                $h = Invoke-RestMethod -Uri "http://127.0.0.1:$McpPort/health" -TimeoutSec 4
                Write-Output "  MCP Health : ok (tunnel_active=$($h.tunnel_active))"
                if ($h.public_url) { Write-Output "  Public URL : $($h.public_url)" }
            } catch { }
            if (Test-Path $UrlFile) {
                $u = (Get-Content $UrlFile -Raw).Trim()
                if ($u) { Write-Output "  Tunnel MCP : $u" }
            }
            exit 0
        }
    }
    Write-Output "gemini-omni is not running."
    exit 1
}

if ($Stop) {
    if (Test-Path $PidFile) {
        $p = (Get-Content $PidFile -Raw).Trim()
        Stop-Process -Id $p -Force -ErrorAction SilentlyContinue
        Remove-Item $PidFile -Force -ErrorAction SilentlyContinue
        Write-Output "Stopped gemini-omni (PID=$p)."
    } else {
        Write-Output "No PID file found."
    }
    exit 0
}

if (-not $Exe) {
    Write-Error "gemini-omni.exe not found in $Root or $Root\target\release\. Install a prebuilt release with scripts\install.ps1 or run 'cargo build --release' first."
    exit 1
}

# Prevent duplicate instances / port collisions when restarting or booting
if (Test-Path $PidFile) {
    $oldPid = (Get-Content $PidFile -Raw).Trim()
    if ($oldPid) {
        $existing = Get-Process -Id $oldPid -ErrorAction SilentlyContinue
        if ($existing) {
            Write-Output "Stopping previous gemini-omni instance (PID=$oldPid)..."
            Stop-Process -Id $oldPid -Force -ErrorAction SilentlyContinue
            Start-Sleep -Milliseconds 600
        }
    }
}

$serveArgs = @(
    "serve",
    "--data-dir", $DataDir,
    "--gateway-port", $GatewayPort,
    "--mcp-port", $McpPort,
    "--admin-port", $AdminPort
)
if ($Tunnel) { $serveArgs += @("--tunnel", $Tunnel) }
if ($Expose) { $serveArgs += @("--tunnel-expose", $Expose) }
if ($HttpsPort -gt 0) { $serveArgs += @("--tunnel-https-port", $HttpsPort) }

$proc = Start-Process -FilePath $Exe -ArgumentList $serveArgs -WindowStyle Hidden -PassThru
$proc.Id | Set-Content -Encoding ascii $PidFile

$health = $null
for ($i = 0; $i -lt 24; $i++) {
    Start-Sleep -Milliseconds 500
    try {
        $health = Invoke-RestMethod -Uri "http://127.0.0.1:$McpPort/health" -TimeoutSec 2
        if ($Tunnel -eq "none" -or $health.tunnel_active -or $i -ge 16) { break }
    } catch { }
}

$tok = if (Test-Path $TokFile) { (Get-Content $TokFile -Raw).Trim() } else { "" }
$admTok = if (Test-Path $AdminTokFile) { (Get-Content $AdminTokFile -Raw).Trim() } else { "" }
Write-Output "Started gemini-omni detached (PID=$($proc.Id))."
Write-Output "  Admin UI   : http://127.0.0.1:$AdminPort/"
Write-Output "  Gateway    : http://127.0.0.1:$GatewayPort/v1"
if ($tok) {
    Write-Output "  MCP Local  : http://127.0.0.1:$McpPort/$tok/mcp"
} else {
    Write-Output "  MCP Local  : http://127.0.0.1:$McpPort/mcp"
}
if ($health -and $health.tunnel_active -and (Test-Path $UrlFile)) {
    $pubMcp = (Get-Content $UrlFile -Raw).Trim()
    if ($pubMcp) { Write-Output "  MCP Funnel : $pubMcp" }
} elseif (Test-Path $UrlFile) {
    $pubMcp = (Get-Content $UrlFile -Raw).Trim()
    if ($pubMcp) { Write-Output "  MCP Funnel : $pubMcp (last known; verify Tailscale status in Dashboard)" }
}
if ($admTok) {
    Write-Output "  Admin Token: $AdminTokFile"
}
Write-Output "  System Tray: Active (right-click the Gemini Omni tray icon to open Dashboard or Exit)"
