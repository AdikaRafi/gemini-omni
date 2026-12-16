param(
    [switch]$Enable,
    [switch]$Disable
)

$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$StartScript = Join-Path $Root "scripts\start.ps1"
$StartupDir = [Environment]::GetFolderPath("Startup")
$LinkPath = Join-Path $StartupDir "GeminiOmni.lnk"

if ($Disable) {
    Remove-Item $LinkPath -Force -ErrorAction SilentlyContinue
    Write-Output "Removed autostart shortcut: $LinkPath"
    exit 0
}

if ($Enable -or (-not $Disable)) {
    $ws = New-Object -ComObject WScript.Shell
    $sc = $ws.CreateShortcut($LinkPath)
    $sc.TargetPath = "powershell.exe"
    $sc.Arguments = "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$StartScript`""
    $sc.WorkingDirectory = $Root
    $sc.WindowStyle = 7
    $sc.Save()
    Write-Output "Installed autostart shortcut: $LinkPath"
}
