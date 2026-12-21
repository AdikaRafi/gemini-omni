param(
    [switch]$Enable,
    [switch]$Disable,
    [switch]$Status
)

$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$StartScript = Join-Path $Root "scripts\start.ps1"
$StartupDir = [Environment]::GetFolderPath("Startup")
$LinkPath = Join-Path $StartupDir "GeminiOmni.lnk"

if ($Status) {
    if (Test-Path $LinkPath) {
        Write-Output "Windows auto-startup is ENABLED: $LinkPath"
        exit 0
    } else {
        Write-Output "Windows auto-startup is DISABLED."
        exit 1
    }
}

if ($Disable) {
    Remove-Item $LinkPath -Force -ErrorAction SilentlyContinue
    Write-Output "Disabled Windows auto-startup (removed: $LinkPath)"
    exit 0
}

if ($Enable -or (-not $Disable)) {
    if (-not (Test-Path $StartupDir)) {
        New-Item -ItemType Directory -Path $StartupDir -Force | Out-Null
    }
    $ws = New-Object -ComObject WScript.Shell
    $sc = $ws.CreateShortcut($LinkPath)
    $sc.TargetPath = "powershell.exe"
    $sc.Arguments = "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$StartScript`""
    $sc.WorkingDirectory = $Root
    $sc.WindowStyle = 7
    $sc.Description = "Gemini Omni Local AI Gateway, MCP Server & Tailscale Funnel"
    $sc.Save()
    Write-Output "Enabled Windows auto-startup (includes Tailscale Funnel): $LinkPath"
}
