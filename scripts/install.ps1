param(
    [string]$InstallDir = $(
        if ($env:GEMINI_OMNI_INSTALL_DIR) {
            $env:GEMINI_OMNI_INSTALL_DIR
        } else {
            $localApp = if ($env:LOCALAPPDATA) { $env:LOCALAPPDATA } else { [Environment]::GetFolderPath("LocalApplicationData") }
            Join-Path $localApp "GeminiOmni"
        }
    ),
    [string]$Version = $(if ($env:GEMINI_OMNI_VERSION) { $env:GEMINI_OMNI_VERSION } else { "latest" }),
    [switch]$NoStart = ($env:GEMINI_OMNI_NO_START -eq "1")
)

$ErrorActionPreference = "Stop"
$Repo = "AdikaRafi/gemini-omni"
$AssetName = "gemini-omni-windows-x86_64.zip"

$arch = $env:PROCESSOR_ARCHITECTURE
if (-not $arch) { $arch = $env:PROCESSOR_ARCHITEW6432 }
if (-not $arch) {
    try {
        $arch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
    } catch { }
}
if (-not $arch -and [Environment]::Is64BitOperatingSystem) {
    $arch = "AMD64"
}
if ($arch -notin @("AMD64", "X64")) {
    Write-Host "Unsupported CPU architecture '$arch' for prebuilt Windows binary." -ForegroundColor Yellow
    Write-Host "Please build from source using README.md: https://github.com/$Repo#step-by-step-manual-installation"
    exit 1
}

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
} catch { }

$Headers = @{ "User-Agent" = "gemini-omni-installer" }

# Use direct github.com release download URLs (avoids api.github.com 60 req/hr unauthenticated rate limit)
if ($Version -eq "latest") {
    $BaseUrl = "https://github.com/$Repo/releases/latest/download"
    $DisplayVersion = "latest"
    try {
        $req = [System.Net.HttpWebRequest]::Create("https://github.com/$Repo/releases/latest")
        $req.Method = "HEAD"
        $req.AllowAutoRedirect = $false
        $req.UserAgent = "gemini-omni-installer"
        $req.Timeout = 10000
        $resp = $req.GetResponse()
        $loc = $resp.Headers["Location"]
        $resp.Close()
        if ($loc -and $loc -match '/releases/tag/([^/?#]+)') {
            $DisplayVersion = $Matches[1]
        }
    } catch { }
} else {
    $BaseUrl = "https://github.com/$Repo/releases/download/$Version"
    $DisplayVersion = $Version
}

$AssetUrl = "$BaseUrl/$AssetName"
$SumsUrl = "$BaseUrl/SHA256SUMS.txt"

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("gemini-omni-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

try {
    $ZipPath = Join-Path $TempDir $AssetName
    Write-Host "Downloading $AssetName ($DisplayVersion)..." -ForegroundColor Cyan
    try {
        Invoke-WebRequest -Uri $AssetUrl -OutFile $ZipPath -Headers $Headers -UseBasicParsing
    } catch {
        $statusCode = $null
        if ($_.Exception.Response) {
            try { $statusCode = [int]$_.Exception.Response.StatusCode } catch { }
        }
        if ($statusCode -eq 404) {
            Write-Host ""
            Write-Host "Prebuilt release asset '$AssetName' was not found for '$Version'." -ForegroundColor Yellow
            Write-Host "Fall back to building from source using README.md:"
            Write-Host "  https://github.com/$Repo#step-by-step-manual-installation"
            exit 1
        }
        throw
    }

    $SumPath = Join-Path $TempDir "SHA256SUMS.txt"
    $HasSums = $false
    try {
        Invoke-WebRequest -Uri $SumsUrl -OutFile $SumPath -Headers $Headers -UseBasicParsing
        $HasSums = $true
    } catch {
        $statusCode = $null
        if ($_.Exception.Response) {
            try { $statusCode = [int]$_.Exception.Response.StatusCode } catch { }
        }
        if ($statusCode -eq 404) {
            Write-Host "Warning: SHA256SUMS.txt not found in release; skipping checksum check." -ForegroundColor Yellow
        } else {
            throw
        }
    }

    if ($HasSums) {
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

    # Clear Mark-of-the-Web on downloaded files if present
    Get-ChildItem -Path $InstallDir -Recurse -File | ForEach-Object {
        Unblock-File -Path $_.FullName -ErrorAction SilentlyContinue
    }

    Write-Host ""
    Write-Host "Installed Gemini Omni ($DisplayVersion) to: $InstallDir" -ForegroundColor Green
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
