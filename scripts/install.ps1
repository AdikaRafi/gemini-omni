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
    [switch]$NoStart = ($env:GEMINI_OMNI_NO_START -eq "1"),
    [switch]$NoAutostart = ($env:GEMINI_OMNI_NO_AUTOSTART -eq "1"),
    [switch]$SkipTailscale = ($env:GEMINI_OMNI_SKIP_TAILSCALE -eq "1"),
    [switch]$TuneTailscaleMetric = ($env:GEMINI_OMNI_TUNE_TAILSCALE_METRIC -eq "1")
)

$ErrorActionPreference = "Stop"
$Repo = "AdikaRafi/gemini-omni"
$AssetName = "gemini-omni-windows-x86_64.zip"

function Find-TailscaleExe {
    $cmd = Get-Command tailscale -ErrorAction SilentlyContinue
    if ($cmd -and $cmd.Source -and (Test-Path $cmd.Source)) {
        return $cmd.Source
    }
    $candidates = @(
        "C:\Program Files\Tailscale\tailscale.exe",
        "C:\Program Files (x86)\Tailscale\tailscale.exe"
    )
    foreach ($c in $candidates) {
        if (Test-Path $c) { return $c }
    }
    return $null
}

function Test-IsAdmin {
    try {
        $id = [Security.Principal.WindowsIdentity]::GetCurrent()
        $principal = New-Object Security.Principal.WindowsPrincipal($id)
        return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    } catch {
        return $false
    }
}

function Set-TailscaleAdapterMetric {
    param([int]$Metric = 100)
    $cmdTip = "Set-NetIPInterface -InterfaceAlias `"Tailscale`" -AddressFamily IPv4,IPv6 -InterfaceMetric $Metric; ipconfig /flushdns"
    if (-not (Test-IsAdmin)) {
        Write-Host "  -TuneTailscaleMetric skipped (requires Administrator PowerShell; no UAC prompt opened)." -ForegroundColor Yellow
        Write-Host "  Run this in an Administrator PowerShell: $cmdTip" -ForegroundColor Yellow
        return
    }
    $prevEap = $ErrorActionPreference
    try {
        $ErrorActionPreference = "Continue"
        $ifaces = @(Get-NetIPInterface -InterfaceAlias "Tailscale" -ErrorAction SilentlyContinue)
        if ($ifaces.Count -eq 0) {
            Write-Host "  Tailscale network adapter not found yet. After it connects, run: $cmdTip" -ForegroundColor Yellow
            return
        }
        $updated = @()
        $failed = @()
        foreach ($af in @("IPv4", "IPv6")) {
            if ($ifaces | Where-Object { $_.AddressFamily -eq $af }) {
                try {
                    Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily $af -InterfaceMetric $Metric -ErrorAction Stop
                    $updated += $af
                } catch {
                    $failed += "${af}: $($_.Exception.Message)"
                }
            }
        }
        if ($updated.Count -gt 0) {
            $null = & ipconfig /flushdns 2>&1
            Write-Host "  Set Tailscale InterfaceMetric=$Metric ($($updated -join ', ')) and flushed DNS cache." -ForegroundColor Green
        }
        foreach ($err in $failed) {
            Write-Host "  Tip: Could not set Tailscale metric for $err" -ForegroundColor Yellow
        }
    } catch {
        Write-Host "  Tip: Run in an Administrator PowerShell: $cmdTip" -ForegroundColor Yellow
    } finally {
        $ErrorActionPreference = $prevEap
    }
}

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
    Write-Host "[1/5] Downloading $AssetName ($DisplayVersion)..." -ForegroundColor Cyan
    $ZipPath = Join-Path $TempDir $AssetName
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
        Write-Host "  SHA256 verified." -ForegroundColor Green
    }

    Write-Host "[2/5] Preparing install folder ($InstallDir)..." -ForegroundColor Cyan
    $ExistingStart = Join-Path $InstallDir "scripts\start.ps1"
    $ExistingPid = Join-Path $InstallDir "omni.pid"
    if (Test-Path $ExistingStart) {
        Write-Host "  Stopping existing Gemini Omni daemon..." -ForegroundColor Yellow
        & powershell -NoProfile -ExecutionPolicy Bypass -File $ExistingStart -Stop | Out-Null
        Start-Sleep -Milliseconds 800
    } elseif (Test-Path $ExistingPid) {
        $oldPid = (Get-Content $ExistingPid -Raw).Trim()
        if ($oldPid) {
            Stop-Process -Id $oldPid -Force -ErrorAction SilentlyContinue
            Start-Sleep -Milliseconds 600
        }
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Write-Host "  Extracting files (existing omni.db, config.json, and tokens are preserved)..." -ForegroundColor Cyan
    Expand-Archive -Path $ZipPath -DestinationPath $InstallDir -Force

    Get-ChildItem -Path $InstallDir -Recurse -File | ForEach-Object {
        Unblock-File -Path $_.FullName -ErrorAction SilentlyContinue
    }

    Write-Host "[3/5] Checking Tailscale & Funnel readiness..." -ForegroundColor Cyan
    $TailscaleReady = $false
    $TailscaleExe = Find-TailscaleExe
    if (-not $SkipTailscale) {
        if (-not $TailscaleExe) {
            $winget = Get-Command winget -ErrorAction SilentlyContinue
            if ($winget) {
                Write-Host "  Tailscale not found. Installing Tailscale via winget..." -ForegroundColor Yellow
                try {
                    & winget install --id Tailscale.Tailscale -e --source winget --accept-package-agreements --accept-source-agreements
                    Start-Sleep -Seconds 2
                    $TailscaleExe = Find-TailscaleExe
                } catch {
                    Write-Host "  Automatic Tailscale install did not complete. Download manually: https://tailscale.com/download/windows" -ForegroundColor Yellow
                }
            } else {
                Write-Host "  Tailscale not found and winget is unavailable. Download Tailscale: https://tailscale.com/download/windows" -ForegroundColor Yellow
            }
        }

        if ($TailscaleExe) {
            Write-Host "  Tailscale found: $TailscaleExe" -ForegroundColor Green
            try {
                $tsJsonRaw = & $TailscaleExe status --json 2>$null
                if ($tsJsonRaw) {
                    $tsStatus = $tsJsonRaw | ConvertFrom-Json
                    if ($tsStatus.BackendState -eq "Running") {
                        $TailscaleReady = $true
                        Write-Host "  Tailscale is connected (BackendState=Running). Funnel will be activated on startup." -ForegroundColor Green
                        # Keep Tailscale from overriding local Wi-Fi/DNS (Funnel keeps working normally)
                        $keepDns = if ($env:GEMINI_OMNI_KEEP_TAILSCALE_DNS) { $env:GEMINI_OMNI_KEEP_TAILSCALE_DNS.Trim().ToLowerInvariant() } else { "" }
                        if ($keepDns -in @("1", "true", "yes", "on")) {
                            Write-Host "  Kept Tailscale DNS setting (GEMINI_OMNI_KEEP_TAILSCALE_DNS=$($env:GEMINI_OMNI_KEEP_TAILSCALE_DNS))." -ForegroundColor Yellow
                        } else {
                            $prevEap = $ErrorActionPreference
                            try {
                                $ErrorActionPreference = "Continue"
                                $null = & $TailscaleExe set --accept-dns=false 2>&1
                                if ($LASTEXITCODE -eq 0) {
                                    Write-Host "  Disabled Tailscale DNS override (--accept-dns=false) to keep local Wi-Fi/DNS fast." -ForegroundColor Green
                                } else {
                                    Write-Host "  Tip: Run 'tailscale set --accept-dns=false' if Tailscale slows down your local Wi-Fi/DNS." -ForegroundColor Yellow
                                }
                            } catch {
                                Write-Host "  Tip: Run 'tailscale set --accept-dns=false' if Tailscale slows down your local Wi-Fi/DNS." -ForegroundColor Yellow
                            } finally {
                                $ErrorActionPreference = $prevEap
                            }
                        }
                        if ($TuneTailscaleMetric) {
                            Set-TailscaleAdapterMetric -Metric 100
                        }
                    } else {
                        Write-Host "  Tailscale is installed but not signed in yet (BackendState=$($tsStatus.BackendState))." -ForegroundColor Yellow
                        Write-Host "  Action: Open the Tailscale icon in Windows System Tray and click 'Log in', then enable Funnel if prompted." -ForegroundColor Yellow
                    }
                }
            } catch {
                Write-Host "  Could not query Tailscale status yet. Open Tailscale from Start Menu and click 'Log in'." -ForegroundColor Yellow
            }
        }
    } else {
        Write-Host "  Skipped Tailscale check (-SkipTailscale)." -ForegroundColor Yellow
    }

    Write-Host "[4/5] Configuring Windows Auto-Startup (default ON)..." -ForegroundColor Cyan
    $AutostartScript = Join-Path $InstallDir "scripts\install-autostart.ps1"
    if (-not $NoAutostart -and (Test-Path $AutostartScript)) {
        & powershell -NoProfile -ExecutionPolicy Bypass -File $AutostartScript -Enable
        Write-Host "  Tip: You can disable auto-startup anytime from the Dashboard toggle or via scripts\install-autostart.ps1 -Disable"
    } else {
        Write-Host "  Skipped Windows Auto-Startup (-NoAutostart)." -ForegroundColor Yellow
    }

    Write-Host ""
    Write-Host "Installed Gemini Omni ($DisplayVersion) to: $InstallDir" -ForegroundColor Green
    Write-Host "Extension folder (Chrome/Brave/Edge Load Unpacked): $InstallDir\extension"
    Write-Host "Note: Because prebuilt binaries are unsigned, Windows SmartScreen may show a prompt on first launch."

    $StartScript = Join-Path $InstallDir "scripts\start.ps1"
    Write-Host "[5/5] Starting Gemini Omni..." -ForegroundColor Cyan
    if (-not $NoStart -and (Test-Path $StartScript)) {
        if ($SkipTailscale) {
            & powershell -NoProfile -ExecutionPolicy Bypass -File $StartScript -Tunnel none
        } else {
            & powershell -NoProfile -ExecutionPolicy Bypass -File $StartScript -Tunnel tailscale -Expose public
        }

        if (-not $SkipTailscale -and $TailscaleExe -and (-not $TailscaleReady)) {
            Write-Host ""
            Write-Host "Next step to activate public HTTPS MCP URL for Gemini:" -ForegroundColor Yellow
            Write-Host "  1. Sign in to Tailscale (System Tray -> Log in)."
            Write-Host "  2. In Dashboard (http://127.0.0.1:8768/), click 'Buka Tunnel MCP' with mode 'tailscale' + 'public (Funnel)'."
            Write-Host "  3. If Tailscale asks to enable Funnel, click the activation link in Tailscale Admin Console once."
            Write-Host "  4. Recommended: run 'tailscale set --accept-dns=false' after signing in so Tailscale does not slow down local Wi-Fi/DNS."
            if ($TuneTailscaleMetric) {
                Write-Host "  5. Then run in an Administrator PowerShell: Set-NetIPInterface -InterfaceAlias `"Tailscale`" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns"
            }
        }
    } else {
        Write-Host "To start later:"
        Write-Host "  powershell -NoProfile -ExecutionPolicy Bypass -File `"$StartScript`""
    }
} finally {
    Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}
