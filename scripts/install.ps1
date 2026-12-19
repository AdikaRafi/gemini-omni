param(
    [string]$InstallDir = $(if ($env:GEMINI_OMNI_INSTALL_DIR) { $env:GEMINI_OMNI_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "GeminiOmni" }),
    [string]$Version = $(if ($env:GEMINI_OMNI_VERSION) { $env:GEMINI_OMNI_VERSION } else { "latest" }),
    [switch]$NoStart = ($env:GEMINI_OMNI_NO_START -eq "1")
)

$ErrorActionPreference = "Stop"
$Repo = "AdikaRafi/gemini-omni"
$AssetName = "gemini-omni-windows-x86_64.zip"

$arch = $env:PROCESSOR_ARCHITECTURE
if ($arch -ne "AMD64" -and $env:PROCESSOR_ARCHITEW6432 -ne "AMD64") {
    Write-Host "Unsupported CPU architecture '$arch' for prebuilt Windows binary." -ForegroundColor Yellow
    Write-Host "Please build from source using README.md: https://github.com/$Repo#step-by-step-manual-installation"
    exit 1
}

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
} catch { }

$Headers = @{ "User-Agent" = "gemini-omni-installer" }
$ApiUrl = if ($Version -eq "latest") {
    "https://api.github.com/repos/$Repo/releases/latest"
} else {
    "https://api.github.com/repos/$Repo/releases/tags/$Version"
}

Write-Host "Checking GitHub Releases for $Repo ($Version)..." -ForegroundColor Cyan
try {
    $release = Invoke-RestMethod -Uri $ApiUrl -Headers $Headers -TimeoutSec 20
} catch {
    $statusCode = $null
    if ($_.Exception.Response) {
        try { $statusCode = [int]$_.Exception.Response.StatusCode } catch { }
    }
    if ($statusCode -eq 404) {
        Write-Host ""
        Write-Host "No prebuilt GitHub Release is published yet for '$Version'." -ForegroundColor Yellow
        Write-Host "Fall back to building from source using README.md:"
        Write-Host "  https://github.com/$Repo#step-by-step-manual-installation"
        exit 1
    }
    throw
}

$zipAsset = $release.assets | Where-Object { $_.name -eq $AssetName } | Select-Object -First 1
$sumAsset = $release.assets | Where-Object { $_.name -eq "SHA256SUMS.txt" } | Select-Object -First 1

if (-not $zipAsset) {
    Write-Host "Release $($release.tag_name) does not include '$AssetName'." -ForegroundColor Yellow
    Write-Host "Fall back to building from source: https://github.com/$Repo#step-by-step-manual-installation"
    exit 1
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("gemini-omni-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

try {
    $ZipPath = Join-Path $TempDir $AssetName
    Write-Host "Downloading $AssetName ($($release.tag_name))..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri $zipAsset.browser_download_url -OutFile $ZipPath -Headers $Headers -UseBasicParsing

    if ($sumAsset) {
        $SumPath = Join-Path $TempDir "SHA256SUMS.txt"
        Invoke-WebRequest -Uri $sumAsset.browser_download_url -OutFile $SumPath -Headers $Headers -UseBasicParsing
        $expectedLine = Get-Content $SumPath | Where-Object { $_ -match "\s+\*?$([regex]::Escape($AssetName))$" } | Select-Object -First 1
        if (-not $expectedLine) {
            throw "Checksum entry for '$AssetName' not found in SHA256SUMS.txt."
        }
        $expectedHash = ($expectedLine -split '\s+')[0].Trim().ToLowerInvariant()
        $actualHash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($actualHash -ne $expectedHash) {
            throw "SHA256 mismatch for $AssetName! Expected $expectedHash, got $actualHash."
        }
        Write-Host "SHA256 verified." -ForegroundColor Green
    } else {
        Write-Host "Warning: SHA256SUMS.txt not found in release; skipping checksum check." -ForegroundColor Yellow
    }

    $ExistingStart = Join-Path $InstallDir "scripts\start.ps1"
    if (Test-Path $ExistingStart) {
        Write-Host "Stopping existing Gemini Omni daemon in $InstallDir..." -ForegroundColor Yellow
        & powershell -NoProfile -ExecutionPolicy Bypass -File $ExistingStart -Stop | Out-Null
        Start-Sleep -Milliseconds 800
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Write-Host "Extracting to $InstallDir (existing omni.db/config.json/tokens are preserved)..." -ForegroundColor Cyan
    Expand-Archive -Path $ZipPath -DestinationPath $InstallDir -Force

    # Clear Mark-of-the-Web on downloaded executable if present
    Get-ChildItem -Path $InstallDir -Recurse -File | ForEach-Object {
        Unblock-File -Path $_.FullName -ErrorAction SilentlyContinue
    }

    Write-Host ""
    Write-Host "Installed Gemini Omni $($release.tag_name) to: $InstallDir" -ForegroundColor Green
    Write-Host "Extension folder (load unpacked in Chrome/Brave/Edge): $InstallDir\extension"
    Write-Host "Note: Because prebuilt binaries are unsigned, Windows SmartScreen may show a prompt on first launch."

    $StartScript = Join-Path $InstallDir "scripts\start.ps1"
    if (-not $NoStart -and (Test-Path $StartScript)) {
        Write-Host ""
        Write-Host "Starting Gemini Omni..." -ForegroundColor Cyan
        & powershell -NoProfile -ExecutionPolicy Bypass -File $StartScript
    } else {
        Write-Host ""
        Write-Host "To start later:"
        Write-Host "  powershell -NoProfile -ExecutionPolicy Bypass -File `"$StartScript`""
    }
} finally {
    Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}
