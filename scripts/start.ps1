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

if ($Status) {
    if (Test-Path $PidFile) {
        $p = (Get-Content $PidFile -Raw).Trim()
        $proc = Get-Process -Id $p -ErrorAction SilentlyContinue
        if ($proc) {
            Write-Output "gemini-omni running (PID=$p, RSS=$([math]::Round($proc.WorkingSet64/1MB,2)) MB)"
            try {
                $h = Invoke-RestMethod -Uri "http://127.0.0.1:$McpPort/health" -TimeoutSec 4
                Write-Output "  MCP Health : ok (tools=$($h.tools_visible)/$($h.tools), tunnel_active=$($h.tunnel_active))"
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

for ($i = 0; $i -lt 16; $i++) {
    Start-Sleep -Milliseconds 500
    try {
        $h = Invoke-RestMethod -Uri "http://127.0.0.1:$McpPort/health" -TimeoutSec 2
        if ($Tunnel -eq "none" -or $h.tunnel_active -or $i -ge 10) { break }
    } catch { }
}

$tok = if (Test-Path $TokFile) { (Get-Content $TokFile -Raw).Trim() } else { "" }
Write-Output "Started gemini-omni detached (PID=$($proc.Id))."
Write-Output "  Gateway   : http://127.0.0.1:$GatewayPort/v1"
Write-Output "  MCP Local : http://127.0.0.1:$McpPort/$tok/mcp"
Write-Output "  Admin UI  : http://127.0.0.1:$AdminPort/"
if (Test-Path $UrlFile) {
    $pubMcp = (Get-Content $UrlFile -Raw).Trim()
    if ($pubMcp) { Write-Output "  MCP Tunnel: $pubMcp" }
}
