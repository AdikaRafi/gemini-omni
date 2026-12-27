<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/hero-light.svg">
    <img src="assets/readme/hero-light.svg" alt="Gemini Omni: Rust daemon for Gemini Web2API gateway, local PC MCP server, and Admin SPA" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="CI Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-13161D?style=flat-square" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/rust-2024-C2410C?style=flat-square" alt="Rust Edition 2024">
  <a href="https://github.com/AdikaRafi/gemini-omni/releases/latest"><img src="https://img.shields.io/github/v/release/AdikaRafi/gemini-omni?style=flat-square&color=0F766E&label=release" alt="Latest Release"></a>
  <img src="https://img.shields.io/badge/platform-windows--first-B45309?style=flat-square" alt="Windows-first">
</p>

<p align="center">
  <strong>English</strong> |
  <a href="README.id.md">Bahasa Indonesia</a> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.es.md">Español</a>
</p>

# Gemini Omni

**Gemini Omni** compiles into a single Rust daemon covering a multi-account Gemini Web2API gateway (`:8081`), a local PC MCP server (`:8767`) with optional Tailscale or Cloudflare tunneling, an Admin SPA embedded in the binary via `rust-embed` (`:8768`), and SQLite FTS5 `SKILL.md` search.

> **Platform & Terms Notice:** Gemini Omni is built **Windows-first** (`win32job`, Windows UI Automation, PowerShell lifecycle scripts, and Windows CI), and also compiles from source on **macOS** and **Linux** (desktop or headless server) with OS-specific fallbacks. The Web2API gateway sends requests using browser session cookies; use it responsibly and at your own risk regarding upstream Terms of Service.

## Contents

| Section | Focus | Best For |
| :--- | :--- | :--- |
| [Dashboard Preview](#dashboard-preview) | Local Control Plane UI snapshot (no local chat bloat) | First look |
| [Capabilities](#capabilities) | 68 PC tools, multi-account pool, Funnel, System Tray, FTS5 skills | Feature overview |
| [OS Compatibility Matrix](#os-compatibility-matrix) | Windows (Tier 1), macOS, Linux Desktop & Headless VPS support | Platform check |
| [Fastest Way: AI Agent Prompt](#fastest-way-let-an-ai-agent-install-it-for-you) | Copy-paste prompt for Claude Code, Cursor, OpenCode, or Codex | Automated setup |
| [Quick Install (Prebuilt Binary, No Rust)](#quick-install-prebuilt-binary-no-rust-required) | One-line PowerShell / POSIX script with Tailscale Funnel & Auto-Startup | Non-AI fast setup |
| [Step-by-Step Manual Installation](#step-by-step-manual-installation) | Manual prebuilt download (no Rust/compile) or build from source | Full manual control |
| [Connect to Gemini (Add MCP Server)](#connect-to-gemini-add-mcp-server) | Exact steps to register your Tailscale Funnel MCP URL inside Gemini | Gemini Web / App users |
| [Add Custom Skills & Plugins Manually](#add-custom-skills--plugins-manually) | Create `SKILL.md`, edit `mcp_servers.json`, or bundle `plugin.json` | Power users & teams |
| [MCP Setup in Gemini Omni](#mcp-setup-in-gemini-omni) | Endpoints, exposure modes (`compact`/`curated`/`full`), and AI clients | Claude, Codex, OpenCode, Cursor |
| [Remote Tunnel Setup (Tailscale & Cloudflare)](#remote-tunnel-setup-tailscale--cloudflare) | Always-on Tailscale Funnel (`https://*.ts.net`) & Cloudflare fallback | Remote HTTPS access |
| [Optional Extras](#optional-extras) | Multi-account failover, OS auto-startup, custom builds, env vars | Production tuning |
| [Troubleshooting](#troubleshooting) | Common Tailscale, Funnel, SmartScreen, and port fixes | Error recovery |
| [Services and Ports](#services-and-ports) | Port map for Gateway (`:8081`), MCP (`:8767`), and Admin (`:8768`) | Reference |
| [Architecture](#architecture) | 7-crate Rust workspace diagram | Contributors |
| [CLI Commands](#cli-commands) | Complete `gemini-omni` subcommand reference (`autostart`, `connect`, etc.) | CLI automation |
| [API Gateway Usage](#api-gateway-usage) | OpenAI / Anthropic / Gemini API examples | App integration |
| [Security and Maintenance](#security-and-maintenance) | Fail-closed defaults, zero-trust TTL tokens, and SQLite compaction | Security review |
| [License](#license) | MIT license details | Legal |

## Dashboard Preview

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/dashboard.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/dashboard-light.png">
    <img src="assets/readme/dashboard.png" alt="Gemini Omni local Admin SPA dashboard in adaptive dark and light mode (sanitized demo data)" width="100%">
  </picture>
</p>

<sub>Adaptive dark/light preview rendered against sanitized demo telemetry: multi-account pool cards, 24h traffic chart, RAM/CPU/skills KPIs, and tunnel status.</sub>

<table>
  <tr>
    <td width="50%">
      <img src="assets/readme/connect-gemini.png" alt="Gemini Omni Connect AI Clients panel with Gemini Add MCP Server setup" width="100%">
      <br><sub><strong>Connect AI Clients</strong>: One-click Gemini Add MCP Server, Claude Code, Cursor, OpenCode, and Codex configs.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/skills-fts5.png" alt="Gemini Omni Skills Registry with SQLite FTS5 search and category filters" width="100%">
      <br><sub><strong>Skills Registry (FTS5)</strong>: Local <code>SKILL.md</code> indexing with fast full-text and trigram routing.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="assets/readme/plugins-mcp.png" alt="Gemini Omni MCP Plugins hub showing cached schemas and lazy on-demand stdio sessions" width="100%">
      <br><sub><strong>MCP Plugins Hub</strong>: Disk-cached tool schemas with lazy on-demand stdio spawning and idle reaping.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/usage-limits.png" alt="Gemini Omni Multi-Account Pool and Usage Limits telemetry view" width="100%">
      <br><sub><strong>Usage &amp; Limits</strong>: Multi-account quota tracking, latency breakdown, and automatic failover status.</sub>
    </td>
  </tr>
</table>

## Capabilities

- **Low-Memory Native Rust Footprint (`v0.6.4`):** Single stripped `lto = "fat"` binary (~7.1 MB; ~7.4 MB full package with embedded SPA, extension, and scripts) with no Electron or WebView2 runtime overhead.
- **Lazy On-Demand MCP Hub & Win32 Job Object Reaper:** Caches external MCP `tools/list` schemas to `mcp_tool_cache.json` (zero Node.js/Python child processes spawned at idle), spawns stdio plugins only when called, and reaps idle child process trees cleanly after 120s (`server.mcp_stdio_idle_timeout_secs`) alongside Windows working-set trimming.
- **Self-Compacting SQLite & Bounded Storage:** Enforces a 2 MB SQLite WAL cap (`journal_size_limit`), automatic FTS5 segment optimization (`optimize`) + `VACUUM`, 64-item `context_blobs` cap, and an 8 MB total `undo/` budget.
- **Always-On Windows Integration:** Default-ON Windows Auto-Startup with Tailscale Funnel (`https://*.ts.net`) boot-retry, plus a native Windows System Tray icon (Open Dashboard, Copy Active MCP URL, clean Exit).
- **Focused Control Plane (No Local Chat Bloat):** Dedicated Dashboard for **Skills (FTS5)**, **MCP Plugins & Tool Policies**, **Multi-Account Failover & Usage**, and **AI Gateway Connect** (`Gemini Add MCP Server`, Claude Code, OpenCode, Codex, Cursor).
- **68 built-in local PC tools** across 14 categories (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context`, and `Skills`).
- **Fail-closed defaults:** Scoped HMAC TTL tokens (`omni1.*`), rightmost `X-Forwarded-For` parsing on loopback proxies, blocked OS/secret paths, approval queue, undo snapshots, and `SecretScrubber` redaction.

### Measured Footprint (v0.6.4)

| Metric | Measured Value | Breakdown / Notes |
| :--- | :--- | :--- |
| **Daemon RAM (Idle)** | **9.28 MB WS** (`11.23 MB` private) | Trims to **1.57 MB WS** (`12.01 MB` private; `12.05 MB` incl. `conhost.exe`) after maintenance; `0` idle Node.js/Python processes |
| **Release Package (Dist)** | **7.41 MB** | `gemini-omni.exe` `7.09 MB` (`lto = "fat"`), `web/` `0.25 MB`, `extension/` `0.04 MB`, `scripts/` `0.03 MB` |
| **Runtime Data (Vacuumed)** | **3.04 MB** | `omni.db` `2.24 MB` (`274` FTS5 skills), `mcp_tool_cache.json` `0.45 MB`, `undo/` `0.23 MB`, `logs/` `0.10 MB`, `omni.db-wal` `0 MB` |
| **Combined Disk Footprint** | **10.45 MB** | Distribution + active runtime data measured on Windows 11 x64 |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/benchmark-ram.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/benchmark-ram-light.png">
    <img src="assets/readme/benchmark-ram.png" alt="Gemini Omni v0.6.4 RAM and disk footprint benchmark on Windows 11 x64" width="100%">
  </picture>
</p>

<sub>Measured v0.6.4 RAM and disk footprint on Windows 11 x64: 9.28 MB idle working set (1.57 MB post-trim), 0 idle Node.js/Python processes, and 10.45 MB combined disk usage.</sub>

## OS Compatibility Matrix

Before installing, check what runs on your operating system based on the actual codebase (`Cargo.toml`, `crates/*`, and `.github/workflows/ci.yml`):

| Operating System | Support Tier | Included Features | Platform-Specific Notes & Limits |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Tier 1 (Primary & CI)** | Full daemon, all 68 tools, `win32job` subprocess isolation, UI Automation (`inspect_ui`, `click_element`), system tray, `cdp-login`, PowerShell scripts (`start.ps1`, `install-autostart.ps1`, `swap-restart.ps1`, `cutover-to-prod.ps1`) | Tested in GitHub Actions (`windows-latest`). Requires Microsoft C++ Build Tools for Rust MSVC linking. |
| **macOS (Apple Silicon / Intel)** | **Tier 2 (Build from Source)** | Core daemon (`serve`), LLM Gateway (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), bundled SQLite FTS5, `connect`, `launch`, `relay`, `mcp-token`, Tailscale/Cloudflare tunnel, `cdp-login` (auto-detects Chrome/Brave/Chromium/Edge in `/Applications`) | `inspect_ui`/`click_element` (UIA) and `win32job` are Windows-only. PowerShell scripts do not apply (run binary directly or via `launchd`). Screen capture and mouse/keyboard tools (`xcap`/`enigo`) require macOS Screen Recording and Accessibility permissions. `open_application` invokes `xdg-open` on non-Windows. |
| **Linux Desktop (X11 / Wayland)** | **Tier 2 (Build from Source)** | Core daemon, LLM Gateway, MCP, Admin SPA, bundled SQLite FTS5, `cdp-login` (auto-detects `/usr/bin/google-chrome`, `brave-browser`, `chromium`), `open_application` (`xdg-open`), `/proc/self/statm` RSS monitoring | `inspect_ui`/`click_element` (UIA) and `win32job` are Windows-only. Building with the default `tray` feature requires GTK3 and AppIndicator development libraries. |
| **Linux Headless / VPS (Ubuntu, Debian, Fedora, Arch)** | **Tier 2 (Minimal Build)** | LLM Gateway (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), bundled SQLite FTS5, `mcp-token`, Tailscale/Cloudflare tunnel, optional `telegram` | Compile with `--no-default-features` to skip `tray-icon` and desktop GUI dependencies. Sync Google cookies via SSH port forwarding to `127.0.0.1:8768` or import exported extension JSON. |

> **Browser requirement for cookie sync:** The `extension/` folder is a Manifest V3 extension compatible with Chromium-based browsers (Google Chrome, Brave, Microsoft Edge, Arc, Vivaldi, Chromium).

---

## Installation Guide (From Zero)

You do **not** need prior Rust or server experience to install Gemini Omni. When a **prebuilt GitHub Release** is published, setup uses about **~10 MB** with **no Rust or C++ compiler required**. Building from source (fallback when no release matches your platform or for development) takes about **10 to 15 minutes** and roughly **5 to 12 GB** on Windows (mostly Rust and Visual Studio Build Tools).

### Fastest Way: Let an AI Agent Install It For You

If you already use an AI coding agent (such as **Claude Code**, **Cursor**, **Antigravity**, **OpenCode**, or **Codex**), copy and paste this prompt into your agent. It tries the **prebuilt release first (no Rust required)**, falls back to building from source only if needed, starts the daemon, and pauses when it is time to sign in to Google.

```text
Please install and set up Gemini Omni (https://github.com/AdikaRafi/gemini-omni) on my computer.

Follow these steps carefully and explain what you are doing in plain language:
1. Detect my operating system (Windows, macOS, Linux Desktop, or headless Linux VPS) and CPU architecture.
2. **Prefer the prebuilt release first (no Rust or C++ Build Tools needed, ~10 MB):**
   - Use the direct release download URLs at https://github.com/AdikaRafi/gemini-omni/releases/latest (avoids `api.github.com` rate limits) and verify SHA256 using `SHA256SUMS.txt`.
   - Windows (x86_64): run `irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex` (installs to `%LOCALAPPDATA%\GeminiOmni` by default).
   - macOS (arm64/x86_64) or Linux (x86_64): run `curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh` (on a headless Linux VPS, pipe into `| GEMINI_OMNI_HEADLESS=1 sh`; installs to `~/.local/share/gemini-omni` by default). On macOS, clear Gatekeeper quarantine (`xattr -d com.apple.quarantine`) on the binary if needed.
   - If a matching prebuilt binary installs cleanly, skip Step 3 entirely.
3. **Fallback (build from source ONLY if no matching prebuilt release exists yet, e.g. HTTP 404, or if I ask to build from source):**
   - Check/install Git, latest stable Rust/Cargo (`tray-icon 0.28` requires Rust 1.92+ for default desktop builds; edition2024 requires 1.85+ minimum), and required C/C++ build tools:
     - Windows: Microsoft Visual Studio C++ Build Tools ("Desktop development with C++" workload).
     - macOS: Xcode Command Line Tools (`xcode-select --install`).
     - Linux: `git`, `build-essential`, `pkg-config`, `libclang-dev`, `libxcb1-dev`, `libxrandr-dev`, `libdbus-1-dev`, `libpipewire-0.3-dev`, `libwayland-dev`, `libegl-dev`, `libgbm-dev`, `libxdo-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`.
   - Ask me before running any command that requires admin/sudo privileges.
   - Clone `https://github.com/AdikaRafi/gemini-omni.git` into a clean folder (tell me the exact path) and run `cargo build --release` (or `cargo build --release --no-default-features` on a headless Linux VPS).
4. Start the Gemini Omni daemon if it is not already running:
   - Windows: `.\scripts\start.ps1` (use `-ExecutionPolicy Bypass` if scripts are blocked; it auto-detects both prebuilt `gemini-omni.exe` and `target\release\gemini-omni.exe`).
   - macOS / Linux: run `<binary> serve --data-dir <install_dir>` in the background (or tell me the exact command to keep running).
5. `cd` into the installation directory (`%LOCALAPPDATA%\GeminiOmni`, `~/.local/share/gemini-omni`, or the cloned repo), wait until ports 8081, 8767, and 8768 respond, then run `<binary> status --json` and `<binary> doctor --json` from that folder (so `doctor` inspects the live `omni.db`).
6. Pause and guide me clearly on how to link my Google Gemini account (either load `<install_dir>/extension/` unpacked in Chrome/Brave/Edge, or run `<binary> cdp-login --account main --label "Primary"` inside `<install_dir>`). Do NOT read, print, or upload the contents of `admin-token.txt` or `secret-token.txt` anywhere outside my machine.
7. Ensure **Tailscale + Funnel** is installed and enabled (`tailscale status --json`, guide me to click **Log in** and enable Funnel in Tailscale Admin Console if prompted). To keep Tailscale from slowing down or hijacking my local Wi-Fi/DNS (without affecting Funnel), run `tailscale set --accept-dns=false`; on Windows, also ask before running elevated PowerShell to raise the `Tailscale` adapter `InterfaceMetric` to `100` (IPv4 & IPv6) and run `ipconfig /flushdns`. Confirm **Windows Auto-Startup** (`scripts\install-autostart.ps1 -Enable`, default ON) and the **System Tray icon** are active.
8. Once I confirm my account is linked, run `<binary> models sync` inside `<install_dir>` (or pass `--data-dir <install_dir>`) and help me with next steps:
   - Show my **Gemini (Add MCP Server)** Funnel URL instructions (`<binary> connect gemini`, keeping secrets redacted unless I ask) so I can add Gemini Omni in Gemini.
   - Connect AI coding clients (`connect claude|cursor|opencode|codex|all --write`).
   - Configure MCP exposure mode (`compact` / `curated` / `full`) or add custom skills (`SKILL.md`) and external MCP servers / plugins (`mcp_servers.json` or `plugins enable`).
```

### Quick Install (Prebuilt Binary, No Rust Required)

> Requires a published [GitHub Release](https://github.com/AdikaRafi/gemini-omni/releases) (`v*` tag built by `.github/workflows/release.yml`). If no release is published yet, the installer will let you know and point to the source-build steps below.

**Windows 10/11 (`x86_64`, PowerShell):**
```powershell
irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex
```

What `install.ps1` does automatically in 5 clear steps (zero manual juggling):
1. Downloads the latest Windows release zip and verifies `SHA256SUMS.txt`.
2. Stops any running instance cleanly before extracting (prevents file-lock errors) while preserving `omni.db`, `config.json`, and existing tokens.
3. Checks for **Tailscale** and installs it automatically via `winget` if missing, then verifies Tailscale login status for **Tailscale Funnel** (`https://*.ts.net`).
4. Enables **Windows Auto-Startup (default ON)** via `scripts\install-autostart.ps1 -Enable` so Gemini Omni + Tailscale Funnel start automatically on every Windows boot (toggle OFF anytime in Dashboard or pass `$env:GEMINI_OMNI_NO_AUTOSTART="1"`).
5. Launches Gemini Omni quietly with the **Windows System Tray icon** (right-click the Gemini Omni icon in the tray / hidden icons to **Open Dashboard**, **Copy Active MCP URL**, or **Exit / Kill Process**) and prints your Dashboard, Gateway, Local MCP, and Funnel MCP URLs.

**macOS (`arm64` / `x86_64`) & Linux (`x86_64`):**
```bash
curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh
# Headless Linux VPS (auto-selected when no DISPLAY/WAYLAND_DISPLAY is set, or force explicitly):
curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | GEMINI_OMNI_HEADLESS=1 sh
```

Customize either installer with `GEMINI_OMNI_INSTALL_DIR`, `GEMINI_OMNI_VERSION`, `GEMINI_OMNI_NO_START=1`, `GEMINI_OMNI_NO_AUTOSTART=1` (Windows), or `GEMINI_OMNI_SKIP_TAILSCALE=1`. Unsigned binaries may trigger a first-launch prompt on Windows SmartScreen (macOS quarantine is cleared by `install.sh`).

---

### Step-by-Step Manual Installation

You have two manual paths: **Option A (Prebuilt Release, no Rust or compiling needed)** is recommended for almost everyone, while **Option B (Build from Source)** is for developers or unsupported CPU architectures.

**What is a terminal?**
- **Windows:** Press the `Win` key, type `PowerShell`, and click **Windows PowerShell** (or **Terminal**).
- **macOS:** Press `Cmd + Space`, type `Terminal`, and press `Enter`.
- **Linux:** Open **Terminal** from your app menu (or press `Ctrl + Alt + T`).

#### Option A: Manual Download Without Rust or Compiling (Recommended)

You do **not** need Git, Rust, Cargo, or Visual Studio Build Tools for this path. Just download the ready-to-run archive (~3.3 to 4.3 MB compressed) and extract it:

1. **Download the matching archive** from the [Latest GitHub Release](https://github.com/AdikaRafi/gemini-omni/releases/latest) (plus `SHA256SUMS.txt` if you want to verify checksums):

   | OS & Architecture | Release File to Download |
   | :--- | :--- |
   | **Windows 10/11 (`x86_64`)** | `gemini-omni-windows-x86_64.zip` |
   | **macOS Apple Silicon (`arm64`)** | `gemini-omni-macos-aarch64.tar.gz` |
   | **macOS Intel (`x86_64`)** | `gemini-omni-macos-x86_64.tar.gz` |
   | **Linux Desktop (`x86_64`)** | `gemini-omni-linux-x86_64.tar.gz` |
   | **Linux Headless / VPS (`x86_64`)** | `gemini-omni-linux-x86_64-headless.tar.gz` |

2. **Extract the archive** into a permanent folder (for example `C:\GeminiOmni` on Windows or `~/gemini-omni` on macOS/Linux). Inside you will already find `gemini-omni.exe` (or `gemini-omni`), `extension/`, and `scripts/`.
3. **Prepare permissions and run directly:**
   - **Windows (PowerShell inside the extracted folder):**
     ```powershell
     # Clear Windows downloaded-file flag (avoids SmartScreen/script warnings)
     Get-ChildItem -Recurse -File | Unblock-File

     # (Optional) Install Tailscale for Gemini HTTPS Funnel if not installed yet
     winget install --id Tailscale.Tailscale -e --source winget
     # Recommended: keep Tailscale from overriding your local DNS (does not affect Funnel)
     tailscale set --accept-dns=false

     # Enable Windows Auto-Startup (default ON: runs Gemini Omni + Tailscale Funnel every boot)
     .\scripts\install-autostart.ps1 -Enable

     # Start Gemini Omni quietly in the background (System Tray icon appears automatically)
     .\scripts\start.ps1
     ```
     *(If Windows SmartScreen still shows a prompt on first launch because the binary is unsigned, click **More info -> Run anyway**. If browsing/DNS feels slower on Windows while Tailscale is on, also run `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` in an **Administrator** PowerShell so Wi-Fi/Ethernet keeps priority.)*
   - **macOS (Terminal inside the extracted folder):**
     ```bash
     xattr -d com.apple.quarantine ./gemini-omni 2>/dev/null || true
     chmod +x ./gemini-omni
     ./gemini-omni serve --data-dir .
     ```
   - **Linux (Terminal inside the extracted folder):**
     ```bash
     chmod +x ./gemini-omni
     ./gemini-omni serve --data-dir .
     ```
4. **Skip Option B (Steps 1 and 2) below** and jump straight to [Step 4: Connect Your Google Gemini Account](#step-4-connect-your-google-gemini-account). *(Wherever later examples show `./target/release/gemini-omni`, simply use `.\gemini-omni.exe` on Windows or `./gemini-omni` on macOS/Linux.)*

---

#### Option B: Build from Source (Optional, for Developers or Custom Architectures)

Use Steps 1 and 2 only if you want to compile Gemini Omni yourself or no prebuilt archive matches your CPU architecture.

#### Step 1: Install the Basic Tools (Pick Your OS)

Gemini Omni uses **Rust Edition 2024**, so you need **Git**, a **C/C++ compiler**, and **Rust 1.85 or newer**.

<details>
<summary><strong>Windows 10 / 11 (Source Build Tools)</strong></summary>

1. Open **PowerShell** and run these two commands one by one (wait for each to finish):
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
   *(If asked to choose an installation option during Rustup, press `Enter` for the default.)*
2. Install **Microsoft C++ Build Tools** (Rust on Windows needs this to create `.exe` files):
   - **Easy GUI way:** Download [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), run the installer, check **Desktop development with C++**, and click **Install**.
   - **Command-line way:**
     ```powershell
     winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```
3. **Close and reopen PowerShell** (this lets Windows recognize the new tools), then check that they work:
   ```powershell
   git --version
   rustc --version
   cargo --version
   ```
   Confirm `rustc --version` shows `1.85.0` or higher. If you already had an older Rust installed, run `rustup update stable`.

</details>

<details>
<summary><strong>macOS (Apple Silicon &amp; Intel)</strong></summary>

1. Open **Terminal** and install **Xcode Command Line Tools** (includes `git` and the compiler):
   ```bash
   xcode-select --install
   ```
   Click **Install** in the popup window and wait until it finishes.
2. Install **Rust** via `rustup`:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
   *(Press `Enter` when asked to proceed with the default installation.)*
3. Verify the versions (`rustc` must be `1.85.0` or higher):
   ```bash
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>Linux Desktop (Ubuntu/Debian, Fedora, Arch)</strong></summary>

1. Open **Terminal** and install Git, the C compiler, `pkg-config`, and desktop tray libraries:
   ```bash
   # Ubuntu / Debian
   sudo apt update
   sudo apt install -y git build-essential pkg-config libclang-dev libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libgbm-dev libxdo-dev libgtk-3-dev libayatana-appindicator3-dev

   # Fedora
   sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel

   # Arch Linux
   sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool
   ```
2. Install **Rust**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
3. Verify the versions (`rustc` must be `1.85.0` or higher):
   ```bash
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>Linux Headless / VPS (No Graphical Desktop)</strong></summary>

1. Install only Git and a C compiler (SQLite is already bundled inside Gemini Omni):
   ```bash
   # Ubuntu / Debian
   sudo apt update && sudo apt install -y git build-essential

   # Fedora
   sudo dnf install -y git gcc

   # Arch Linux
   sudo pacman -S --needed git base-devel
   ```
2. Install **Rust**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
   In Step 2 below, use `--no-default-features` so Cargo skips desktop GUI dependencies.

</details>

#### Step 2: Download and Build Gemini Omni

Run these commands in your terminal. The first build downloads dependencies and compiles all 7 Rust crates plus the built-in dashboard. Expect it to take **2 to 5 minutes**; seeing lots of `Compiling ...` lines is completely normal.

**Windows (PowerShell):**
```powershell
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```
Output file: `.\target\release\gemini-omni.exe`

**macOS / Linux Desktop:**
```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```
Output file: `./target/release/gemini-omni`

**Linux Headless / VPS (minimal build):**
```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release --no-default-features
```
Output file: `./target/release/gemini-omni`

#### Step 3: Install Tailscale (Funnel) & Start Gemini Omni

To let **Gemini** or remote AI apps reach your PC over a stable HTTPS URL, install and sign in to **Tailscale** first (already automated if you used `scripts/install.ps1`):

```powershell
# Windows: install Tailscale if not installed yet, then open Tailscale from Start Menu / Tray -> Log in
winget install --id Tailscale.Tailscale -e --source winget

# Enable Windows Auto-Startup (default ON: runs Gemini Omni + Tailscale Funnel every boot)
.\scripts\install-autostart.ps1 -Enable

# Start Gemini Omni quietly in the background (with Tailscale Funnel active by default)
.\scripts\start.ps1

# Check status, RAM usage, and active Funnel URL
.\scripts\start.ps1 -Status

# Stop it anytime (or right-click the Gemini Omni icon in Windows System Tray -> Exit)
.\scripts\start.ps1 -Stop
```
> **Note:** If Windows says scripts are disabled, run this instead:
> `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`

**macOS / Linux (or Windows foreground testing):**
```bash
# Prebuilt archive: run ./gemini-omni serve (source build: ./target/release/gemini-omni serve)
# Keep this terminal window open while using Gemini Omni (press Ctrl+C to stop)
./gemini-omni serve
```

On first launch, Gemini Omni automatically creates 4 files in the `gemini-omni` folder:

| File | What It Is (Plain English) | Share It? |
| :--- | :--- | :--- |
| `config.json` | Settings for ports, routing, security rules, and tunnels | No (local config) |
| `omni.db` | Local database storing linked accounts, models, and skill search index | **No (private)** |
| `admin-token.txt` | Password for the local dashboard (`http://127.0.0.1:8768/`) and browser extension | **Never share** |
| `secret-token.txt` | Password used by AI apps to call the gateway (`:8081`) and MCP server (`:8767`) | **Never share** |

#### Step 4: Connect Your Google Gemini Account

Gemini Omni needs at least one signed-in Google Gemini account. Pick whichever option feels easier.

**Option A: Browser Extension (Recommended for Beginners)**
1. Open Chrome (`chrome://extensions`), Brave (`brave://extensions`), or Edge (`edge://extensions`).
2. Turn **ON** the **Developer mode** switch (top-right corner).
3. Click **Load unpacked**, then choose the `extension` folder inside your `gemini-omni` folder.
4. Open [https://gemini.google.com/app](https://gemini.google.com/app) and sign in to Google.
5. Click the **Gemini Omni Cookie Sync** icon in your browser toolbar.
6. Open `admin-token.txt` inside your `gemini-omni` folder, copy the entire text, and paste it into **Admin Token** in the extension popup.
7. Optionally type a label (like `Primary`), then click **Sync to Gemini Omni**. Wait until the popup shows a success message.

**Option B: Built-in Login Command (No Extension Needed)**
Requires Chrome, Brave, Edge, or Chromium installed on your computer:
```powershell
# Windows
.\target\release\gemini-omni.exe cdp-login --account main --label "Primary"
```
```bash
# macOS / Linux
./target/release/gemini-omni cdp-login --account main --label "Primary"
```
A separate browser window opens Google Gemini. Sign in normally; Gemini Omni saves your session automatically and closes the window when done.

#### Step 5: Open the Dashboard and Verify It Works

1. Open [http://127.0.0.1:8768/](http://127.0.0.1:8768/) in your browser.
2. Paste the contents of `admin-token.txt` to log in. You should see your synced Google account and live status.
3. Run these quick check commands in your terminal (on Windows, replace `./target/release/gemini-omni` with `.\target\release\gemini-omni.exe`):
   ```bash
   ./target/release/gemini-omni status --json
   ./target/release/gemini-omni doctor --json
   ./target/release/gemini-omni models sync
   ```
   Optional end-to-end chat test:
   ```bash
   ./target/release/gemini-omni doctor --live-probe
   ```

#### Step 6: Connect Your AI Apps (Gemini, Claude Code, OpenCode, Codex, Cursor)

Open the focused **Admin Control Plane** at `http://127.0.0.1:8768/` -> **Gateway & Connect** (or use the CLI below). Local agent chat is intentionally removed so the dashboard stays dedicated to **Skills**, **MCP Plugins**, **Tunnel / Auto-Startup**, and **AI Gateway** setup.

```bash
# Preview snippets for Gemini, Claude Code, OpenCode, Codex, and Cursor (secrets redacted)
./target/release/gemini-omni connect all

# Show Gemini Add MCP Server instructions and Funnel URL
./target/release/gemini-omni connect gemini --show-secrets

# Auto-write config for one client (choose: claude | cursor | opencode | codex | all)
./target/release/gemini-omni connect claude --write
./target/release/gemini-omni connect cursor --write
./target/release/gemini-omni connect opencode --write
./target/release/gemini-omni connect codex --write

# Undo / remove Gemini Omni from a client
./target/release/gemini-omni connect claude --remove
```

*(If you do not want to modify global client configs, you can run isolated sessions with `launch claude` or `launch agy`.)*

---

### Connect to Gemini (Add MCP Server)

Use this step-by-step guide to connect your PC to **Gemini** via Gemini's **Add MCP Server** feature:

1. **Ensure Tailscale Funnel is active:**
   - Open `http://127.0.0.1:8768/` -> **Dashboard** -> **MCP Tunnel** panel.
   - Verify **Tunnel Mode** is `tailscale` and **Tailscale Exposure** is `public (Funnel - internet)` (the default in `v0.6.3`), then click **Start MCP Tunnel** if not already active.
   - If Tailscale reports that Funnel is not enabled on your tailnet yet, open the link printed in the status box (Tailscale Admin Console) and click **Enable Funnel** once, then retry.
2. **Copy your HTTPS MCP Server URL:**
   - Go to **Gateway & Connect** -> **Gemini (Add MCP)** tab, check **Show secrets**, and copy the **Direct MCP Server URL** (`https://<your-pc>.ts.net/<token>/mcp`).
   - *(Tip: you can also right-click the **Gemini Omni System Tray icon** -> **Salin URL MCP Aktif** to copy the live URL straight to your clipboard, or mint a time-limited token with `gemini-omni mcp-token --ttl 2h --scope full --json`.)*
3. **Add the server inside Gemini:**
   - Open Gemini -> open **Settings / Tools / MCP / Extensions** -> click **Add MCP Server**.
   - **Server Name:** `Gemini Omni`
   - **Server URL:** paste `https://<your-pc>.ts.net/<token>/mcp` (or use `https://<your-pc>.ts.net/mcp` with header `Authorization: Bearer <token>` if custom headers are supported).
   - Click **Save / Connect**.
4. **Verify the connection:**
   - Start a chat and mention `@Gemini Omni` (for example: *"Check my PC system info and list files in my project folder"*). Gemini will discover the 9 compact meta-tools (`omni_discover_tools`, `omni_call_readonly`, `omni_batch_read`, `omni_call_tool`, `omni_run_pipeline`, `omni_job_start`, `omni_job_status`, `omni_ctx_query`, `omni_skills_router`).

---

### Add Custom Skills & Plugins Manually

#### 1. Add a Custom Skill (`SKILL.md`)

Gemini Omni automatically indexes `SKILL.md` files into SQLite FTS5 from these directories:

| Directory | Scope | Trust Tier |
| :--- | :--- | :--- |
| `<project>/.agents/skills/<skill-name>/SKILL.md` or `.agent/skills/<skill-name>/SKILL.md` | Workspace | `trusted` |
| `~/.gemini/config/skills/<skill-name>/SKILL.md` | Global Gemini | `sandboxed` |
| `~/.agents/skills/<skill-name>/SKILL.md` | Global Agents | `sandboxed` |
| `~/.claude/skills/<skill-name>/SKILL.md` | Global Claude | `sandboxed` |
| Custom paths in `config.json` -> `skills.extra_roots[]` | Custom | `sandboxed` |

1. Create a folder and a `SKILL.md` file with YAML frontmatter:
   ```markdown
   ---
   name: my-custom-skill
   description: Short summary of when AI clients should load this skill.
   ---

   # My Custom Skill

   1. Inspect project structure before making edits.
   2. Run tests after each change and report concrete results.
   ```
   *(Optional: place extra guides or helper scripts inside `references/` or `scripts/` beside `SKILL.md`.)*
2. Re-index your skills from **Dashboard -> Skills (FTS5) -> Sync Skills** or via CLI:
   ```bash
   ./target/release/gemini-omni skills sync
   ./target/release/gemini-omni skills search "my-custom-skill"
   ```

#### 2. Add a Custom Plugin or External MCP Server Manually

Choose whichever workflow fits your setup:

- **Method A (Dashboard Form):** Open `http://127.0.0.1:8768/` -> **Plugins & Tools** -> expand **Add or Manage Custom MCP Servers**, choose `stdio` or `http`, enter Command/URL and optional args, then submit. Gemini Omni saves `mcp_servers.json` atomically and reloads tools immediately.
- **Method B (Edit `mcp_servers.json` directly):** Add an entry to `mcp_servers.json` in your Gemini Omni data directory (supports both `stdio` and `http`, and automatically wraps `npx`/`uvx`/`.cmd` via `cmd /c` on Windows), then click **Sync All Plugins** or run `gemini-omni plugins sync`.
- **Method C (Create a Plugin Bundle Folder):** Create `~/.gemini/config/plugins/<plugin-id>/plugin.json` (plus optional `skills/` and `rules/` subfolders):
  ```json
  {
    "name": "my-team-plugin",
    "displayName": "My Team Plugin",
    "description": "Custom MCP tools, skills, and workspace rules",
    "mcpServers": {
      "team-mcp": {
        "command": "npx",
        "args": ["-y", "@org/team-mcp"]
      }
    }
  }
  ```
  Then enable it with an explicit security policy (`allow`, `ask`, or `deny`) in the Dashboard or via CLI:
  ```bash
  ./target/release/gemini-omni plugins list --json
  ./target/release/gemini-omni plugins enable my-team-plugin --policy allow
  ./target/release/gemini-omni plugins sync --json
  ```

---

### MCP Setup in Gemini Omni

Gemini Omni works as **both** an MCP **server** (exposing PC tools, skills, and plugins to AI clients on `:8767`) and an MCP **hub** (importing external `stdio` / `http` MCP servers and plugins into Gemini Omni).

#### A. Expose Gemini Omni's MCP Server to AI Clients (`:8767`)

| Endpoint | Method / Auth | Purpose |
| :--- | :--- | :--- |
| `http://127.0.0.1:8767/{token}/mcp` | Path token | Streamable HTTP (default for most clients) |
| `http://127.0.0.1:8767/mcp` | `Authorization: Bearer <token>` or `X-Api-Key: <token>` | Streamable HTTP without placing token in URL |
| `http://127.0.0.1:8767/{token}/sse` | Path token (messages at `/{token}/messages/`) | SSE transport (legacy clients; also `/sse` + `/messages/` with header auth) |
| `http://127.0.0.1:8767/health` | Minimal unauthenticated (extended with auth) | Readiness, tool counts, and tunnel status |

- **Query-string auth (`?token=` / `?access_token=`):** By default accepts short-lived **`omni1.*` HMAC TTL tokens only** (`server.mcp_allow_legacy_query_master_token: false`).
- **Auto-wire supported clients:** Use Step 6 above (`gemini-omni connect claude|cursor|opencode|codex|all --write`).
- **Manual config for any generic MCP client** (replace `<token>` with `secret-token.txt` locally, or an `omni1.*` token for remote/read-only access):
  ```json
  {
    "mcpServers": {
      "gemini-omni": {
        "type": "http",
        "url": "http://127.0.0.1:8767/mcp",
        "headers": {
          "Authorization": "Bearer <token>"
        }
      }
    }
  }
  ```
- **Mint a short-lived token (recommended for remote or shared clients):**
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ./target/release/gemini-omni mcp-token --ttl 2h --scope full --ip 203.0.113.10 --json
  ```

#### B. Choose the MCP Exposure Mode

Set `server.mcp_exposure_mode` in `config.json`, change the dropdown in **Admin Dashboard** (`http://127.0.0.1:8768/`) -> **Plugins & Tools** -> **Tool Policies**, or call `PUT /api/mcp/exposure-mode` (with header `x-admin-token: <admin-token.txt>`):

| Mode | Tools Advertised on `tools/list` | Best For |
| :--- | :--- | :--- |
| `compact` *(default)* | **9 meta-tools** (`omni_discover_tools`, `omni_call_readonly`, `omni_batch_read`, `omni_call_tool`, `omni_run_pipeline`, `omni_job_start`, `omni_job_status`, `omni_ctx_query`, `omni_skills_router`) | Token-efficient sessions with hundreds of plugins/tools |
| `curated` | 9 meta-tools + up to **15 core tools** (`get_system_info`, `read_file`, `write_file`, `edit_file`, `list_directory`, `search_files`, `run_command`, `git_status`, `git_diff`, `git_log`, `list_processes`, `list_windows`, `take_screenshot`, `memory_read`, `memory_write`) | Direct tool calling without flooding context |
| `full` | 9 meta-tools + all policy-allowed raw tools | Clients that want every tool schema directly |

```bash
curl -X PUT http://127.0.0.1:8768/api/mcp/exposure-mode \
  -H "x-admin-token: $(cat admin-token.txt)" \
  -H "Content-Type: application/json" \
  -d '{"mode":"compact"}'
```

Extra `server` options in `config.json`: `mcp_always_allow_hints` (default `false`), `mcp_allow_legacy_query_master_token` (default `false`), and `mcp_allowed_origins` (default `[]`; loopback and the active tunnel `public_url` origin are automatically permitted for browser requests).

#### C. Add External MCP Servers & Plugins Into Gemini Omni

Imported tools are registered as `<server_id>__<tool_name>` and become searchable via `omni_discover_tools` (and visible directly in `full` mode when policy allows). Read-only classification defaults conservatively unless the upstream server advertises `annotations.readOnlyHint`.

1. **Via Admin Dashboard (easiest):** Open `http://127.0.0.1:8768/` -> **Plugins & Tools**:
   - Auto-discovered plugins (**REA**, **`rust-anything`**, **AGY**, **Claude**) appear under **Discovered Plugins**: click **Enable** (`allow`) or **Enable (Ask)** (`ask`), then **Sync All Plugins**.
   - Custom servers: expand **Add or Manage Custom MCP Servers**, fill **ID Server**, **Transport** (`stdio` or `http`), **Command / URL**, and optional space-separated **Args**, then click **Add MCP Server**.
2. **Via `mcp_servers.json` (in your data directory):** Edit directly (supports `headers`, `env`, and `cwd` too), then sync via CLI or restart:
   ```json
   {
     "servers": [
       {
         "id": "filesystem-extra",
         "name": "filesystem-extra",
         "transport": "stdio",
         "command": "npx",
         "args": ["-y", "@modelcontextprotocol/server-filesystem", "."],
         "url": "",
         "headers": {},
         "env": {},
         "cwd": null,
         "enabled": true
       },
       {
         "id": "remote-mcp",
         "name": "remote-mcp",
         "transport": "http",
         "command": "",
         "args": [],
         "url": "https://example.com/mcp",
         "headers": {
           "Authorization": "Bearer <your-upstream-token>"
         },
         "env": {},
         "cwd": null,
         "enabled": true
       }
     ]
   }
   ```
   *(On Windows, `npx`, `npm`, `uvx`, `bunx`, `.cmd`, and `.bat` commands are automatically executed via `cmd /c`. HTTP servers may respond with JSON or `data:` SSE lines.)*
3. **Via CLI or Admin API:**
   ```bash
   ./target/release/gemini-omni plugins list --json
   ./target/release/gemini-omni plugins enable <plugin-id> --policy allow
   ./target/release/gemini-omni plugins disable <plugin-id>
   ./target/release/gemini-omni plugins sync --json
   ```
   Admin API endpoints (with `x-admin-token`): `GET /api/mcp-servers`, `POST /api/mcp-servers` (same JSON object as one entry in `servers[]`; saves atomically and calls `sync_registry`), and `DELETE /api/mcp-servers/{id}`.

---

### Remote Tunnel Setup (Tailscale & Cloudflare)

Expose your local MCP server (`:8767`) over HTTPS so remote or cloud AI clients can connect securely. Only port `:8767` is tunneled; the Admin Dashboard (`:8768`) stays locked to `127.0.0.1`.

#### Option 1: Tailscale (Recommended, Default Funnel `https://*.ts.net` URL)

1. **Install and sign in to Tailscale:**
   - **Windows 10/11:** Install with `winget install -e --id Tailscale.Tailscale` (or download the `.exe`/`.msi` from `tailscale.com/download`), then open the tray icon and click **Log in**. Gemini Omni detects `tailscale.exe` from `PATH` or `C:\Program Files\Tailscale\tailscale.exe`.
   - **macOS:** Install the **Standalone** or **App Store** app from Tailscale and symlink its CLI onto `PATH` (`sudo ln -s /Applications/Tailscale.app/Contents/MacOS/Tailscale /usr/local/bin/tailscale`), **or** install the open-source CLI via Homebrew (`brew install --formula tailscale && sudo brew services start tailscale && sudo tailscale up`). *(Port forwarding works with all three variants; sharing local files/directories with Funnel requires the open-source variant.)*
   - **Linux:**
     ```bash
     curl -fsSL https://tailscale.com/install.sh | sh
     sudo tailscale up
     # Optional: allow your non-root user to manage Serve/Funnel
     sudo tailscale set --operator="$USER"
     ```
2. **Verify Tailscale is running:**
   ```bash
   tailscale status --json
   ```
   Confirm `"BackendState": "Running"` and a non-empty `"DNSName"` under `"Self"` (for example, `my-pc.tail1234.ts.net.`). Funnel requires Tailscale **v1.38.3 or newer**.
   - **Prevent Tailscale from affecting your local Wi-Fi / DNS (recommended):**
     ```bash
     # All OS: stop Tailscale from overriding local DNS (Funnel & Serve keep working normally)
     tailscale set --accept-dns=false
     ```
     ```powershell
     # Windows (Administrator PowerShell): keep Wi-Fi/Ethernet prioritized over the Tailscale adapter
     Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4 -InterfaceMetric 100
     Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv6 -InterfaceMetric 100
     ipconfig /flushdns
     ```
3. **Enable tailnet prerequisites** (in the Tailscale Admin Console at `https://login.tailscale.com/admin/`):
   - **DNS -> MagicDNS:** Enable **MagicDNS** (required for both `private` Serve and `public` Funnel).
   - **DNS -> HTTPS Certificates:** Click **Enable HTTPS** and acknowledge that device and tailnet DNS names are recorded in public Certificate Transparency logs. Avoid repeatedly toggling HTTPS certificates, since exceeding Let's Encrypt rate limits can require up to a ~34-hour wait.
   - **Access controls -> Funnel** *(only needed for `public` mode)*: Expand **Funnel** and click **Add Funnel to policy** (or add the `nodeAttrs` rule below as an Owner/Admin/Network admin). Public DNS records for new `*.ts.net` names can take up to ~10 minutes to propagate.
     ```json
     "nodeAttrs": [
       {
         "target": ["autogroup:member"],
         "attr": ["funnel"]
       }
     ]
     ```
4. **Start the Tailscale tunnel (pick one method):**
   - **Admin Dashboard (easiest):** Open `http://127.0.0.1:8768/` -> **MCP Tunnel** card -> select **Tunnel Mode** `tailscale`, **Tailscale Exposure** `private` (Serve, tailnet-only) or `public` (Funnel, internet), **HTTPS Port** (`443`, `8443`, or `10000`), then click **Start MCP Tunnel**. Copy the URL from **Active MCP Endpoint URL**.
   - **CLI / `start.ps1`:**
     ```powershell
     # Windows: public (internet, Funnel - default in v0.6.3) or private (tailnet only, Serve)
     .\scripts\start.ps1 -Tunnel tailscale -Expose public
     .\scripts\start.ps1 -Tunnel tailscale -Expose private -HttpsPort 8443
     ```
     ```bash
     # macOS / Linux
     ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
     ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
     ```
     *(Add `--tunnel-force-overwrite` only when calling `gemini-omni serve` directly and intentionally replacing an existing foreign mapping on that port.)*
   - **`config.json` & Admin API:**
     ```json
     "tunnel": {
       "mode": "tailscale",
       "target_port": 8767,
       "expose": "public",
       "https_port": 443,
       "force_overwrite": false,
       "tunnel_idle_timeout_minutes": 0
     }
     ```
     ```bash
     curl -X POST http://127.0.0.1:8768/api/tunnel/start \
       -H "x-admin-token: $(cat admin-token.txt)" \
       -H "Content-Type: application/json" \
       -d '{"mode":"tailscale","expose":"public","https_port":8443}'
     ```
5. **Verify, check status, or stop:**
   - Under the hood, Gemini Omni runs `tailscale serve --bg --https=<port> 127.0.0.1:<mcp_port>` (`private`) or `tailscale funnel --bg --https=<port> 127.0.0.1:<mcp_port>` (`public`).
   - Generated URLs are saved to `public-url.txt`: `https://<dns>[:<port>]/{token}/mcp`, `/{token}/sse`, and `/health`.
   - **Safety guards:** Startup rejects HTTPS ports other than `443`, `8443`, or `10000`, refuses to overwrite foreign Serve/Funnel mappings unless `force_overwrite` is `true`, and **refuses to escalate** a foreign private `Serve` mapping into a public `Funnel`. Stopping only tears down mappings owned by Gemini Omni:
     ```bash
     ./target/release/gemini-omni tunnel status --json
     ./target/release/gemini-omni tunnel stop
     ```
   - **Security tip for `public` Funnel:** Use short-lived `omni1.*` tokens (`gemini-omni mcp-token --ttl 30m --scope readonly --json`) instead of sharing your permanent master token URL, and consider setting `tunnel.tunnel_idle_timeout_minutes` (for example, `15` or `30`).

#### Option 2: Cloudflare Quick Tunnel (Temporary `*.trycloudflare.com` URL)

Requires `cloudflared` on `PATH` (or in `C:\Program Files (x86)\cloudflared\` / `C:\Program Files\cloudflared\` on Windows). No account needed; URL changes each run:

```powershell
# Windows
.\scripts\start.ps1 -Tunnel cloudflare
```
```bash
# macOS / Linux
./target/release/gemini-omni serve --tunnel cloudflare
```

---

### Optional Extras

You can skip this entire section if the basic setup above already does everything you need.

<details>
<summary><strong>Add Multiple Google Accounts (Auto-Failover)</strong></summary>

Add 2 or more Google accounts so Gemini Omni switches automatically if one hits rate limits (`429`) or expires (`401`):
- **Extension:** Sign in to Gemini in multiple browser profiles/tabs and click **Sync to Gemini Omni** on each (or **Sync All Tabs**).
- **CLI:** Run `cdp-login` with a new `--account` name:
  ```bash
  ./target/release/gemini-omni cdp-login --account backup1 --label "Work Backup"
  ./target/release/gemini-omni models sync
  ```
- Choose routing in the Admin Dashboard (`http://127.0.0.1:8768/`) or `config.json` (`gateway.routing_strategy`): `priority_failover` (default), `round_robin`, or `pinned`.

</details>

<details>
<summary><strong>Auto-Start When You Log In (Windows, macOS, Linux)</strong></summary>

**Windows (Default ON in `v0.6.3`, includes automatic Tailscale Funnel boot-retry):**
- Toggle ON/OFF anytime from **Admin Dashboard -> Dashboard -> Auto-Startup Windows (+ Tailscale Funnel)**, or via CLI / PowerShell:
```powershell
# PowerShell script
.\scripts\install-autostart.ps1 -Status
.\scripts\install-autostart.ps1 -Enable
.\scripts\install-autostart.ps1 -Disable

# Native CLI
.\gemini-omni.exe autostart status --json
.\gemini-omni.exe autostart enable
.\gemini-omni.exe autostart disable
```
*(When running in the background on Windows, the **Gemini Omni logo** appears in the Windows System Tray / Hidden Icons. Right-click it to open the Dashboard, copy the live MCP URL, or **Exit / Kill Process** cleanly.)*

**macOS (`launchd`):** Save as `~/Library/LaunchAgents/com.gemini-omni.plist` (replace `/path/to/gemini-omni`):
```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.gemini-omni</string>
  <key>ProgramArguments</key>
  <array>
    <string>/path/to/gemini-omni/target/release/gemini-omni</string>
    <string>serve</string><string>--data-dir</string><string>/path/to/gemini-omni</string>
  </array>
  <key>WorkingDirectory</key><string>/path/to/gemini-omni</string>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardOutPath</key><string>/path/to/gemini-omni/logs/launchd.out.log</string>
  <key>StandardErrorPath</key><string>/path/to/gemini-omni/logs/launchd.err.log</string>
</dict>
</plist>
```
Run `mkdir -p /path/to/gemini-omni/logs && launchctl load -w ~/Library/LaunchAgents/com.gemini-omni.plist`.

**Linux (`systemd --user`):** Save as `~/.config/systemd/user/gemini-omni.service` (replace `/path/to/gemini-omni`):
```ini
[Unit]
Description=Gemini Omni Daemon
After=network-online.target

[Service]
Type=simple
WorkingDirectory=/path/to/gemini-omni
ExecStart=/path/to/gemini-omni/target/release/gemini-omni serve --data-dir /path/to/gemini-omni
Restart=on-failure
RestartSec=3

[Install]
WantedBy=default.target
```
Run `systemctl --user daemon-reload && systemctl --user enable --now gemini-omni` (on headless VPS, add `loginctl enable-linger "$USER"`).

</details>

<details>
<summary><strong>Advanced Options (Custom Builds, Zero-Trust Tokens, Env Vars, Upgrades)</strong></summary>

- **Cargo Feature Flags** (`default = ["cdp-browser", "tray", "telegram"]`):
  ```bash
  cargo build --release --no-default-features                     # Headless minimal
  cargo build --release --no-default-features --features telegram # Headless + Telegram
  cargo build --release --no-default-features --features cdp-browser # Desktop without tray
  ```
- **Isolated launch & subagent relays:**
  ```bash
  ./target/release/gemini-omni launch claude --dry-run
  ./target/release/gemini-omni launch agy
  ./target/release/gemini-omni relay install --target antigravity
  ./target/release/gemini-omni relay install --target claude
  ```
- **Custom ports & data dir:**
  ```bash
  ./target/release/gemini-omni serve --data-dir /srv/gemini-omni --gateway-port 8081 --mcp-port 8767 --admin-port 8768
  ```
  `admin.host` is locked to `127.0.0.1` and port collisions fail fast at startup.
- **Short-lived HMAC tokens (`omni1.*`):**
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ./target/release/gemini-omni mcp-token --ttl 2h --scope full --ip 203.0.113.10 --json
  ```
- **Skills & MCP plugins:**
  ```bash
  ./target/release/gemini-omni skills sync --json
  ./target/release/gemini-omni skills search "readme audit" --limit 5
  ./target/release/gemini-omni plugins list --json
  ./target/release/gemini-omni plugins enable <plugin-id>
  ./target/release/gemini-omni plugins sync --json
  ```
- **Environment variables:**
  - `OMNI_CDP_BROWSER_BIN`: Custom path to Chrome/Brave/Edge/Chromium binary.
  - `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS`: Override SQLite maintenance interval.
  - `GEMINI_OMNI_TELEGRAM_TOKEN` / `GEMINI_OMNI_TELEGRAM_CHATS`: Telegram bot credentials & allowlisted chat IDs.
  - `GEMINI_OMNI_LOOPBACK_UPSTREAM`: Local loopback upstream override for testing.
- **Staged upgrades & SQLite vacuum:** Windows provides `scripts/swap-restart.ps1` and `scripts/cutover-to-prod.ps1`. Compact `omni.db` with `POST http://127.0.0.1:8768/api/control/maintenance?vacuum=1` and header `x-admin-token: <admin-token.txt>`.

</details>

### Troubleshooting

<details>
<summary><strong>Common Problems and How to Fix Them</strong></summary>

| Problem | OS | Fix |
| :--- | :--- | :--- |
| `error: feature edition2024 is required` | All | Your Rust version is older than 1.85. Run `rustup update stable` and check `rustc --version`. |
| `linker 'link.exe' not found` | Windows | Install Visual Studio Build Tools with **Desktop development with C++**, then reopen PowerShell. |
| `running scripts is disabled on this system` | Windows | Run `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1` or start `.\target\release\gemini-omni.exe serve`. |
| `HTTP 401 Unauthorized` on `:8081` | All | Pass `Authorization: Bearer <secret-token.txt>` or set `"allow_unauthenticated_localhost": true` under `"gateway"` in `config.json`. |
| `No Chrome/Brave/Edge binary found` | All | Install a Chromium browser or set `OMNI_CDP_BROWSER_BIN` to the full path of the browser executable. |
| Screen/mouse/keyboard tools fail | macOS | Grant **Screen Recording** and **Accessibility** permissions in **System Settings -> Privacy & Security**. |
| Build fails on `gtk-sys` / `libappindicator` | Linux | Install `libgtk-3-dev libayatana-appindicator3-dev` or build with `--no-default-features --features cdp-browser`. |
| Syncing cookies on a Headless Linux VPS | Linux | Forward port `8768` (`ssh -L 8768:127.0.0.1:8768 user@vps`) and use the browser extension locally with the VPS's `admin-token.txt`. |
| `PortCollision` / `address already in use` | All | Stop any running instance (`.\scripts\start.ps1 -Stop`) or pass `--gateway-port`, `--mcp-port`, `--admin-port`. |
| `Tailscale binary not found` | All | Install Tailscale (`winget install -e --id Tailscale.Tailscale` on Windows, `curl -fsSL https://tailscale.com/install.sh \| sh` on Linux). On macOS, symlink `/Applications/Tailscale.app/Contents/MacOS/Tailscale` to `/usr/local/bin/tailscale` or run `brew install --formula tailscale`. |
| `Tailscale BackendState is '...'` / `MagicDNS name is empty` | All | Run `tailscale up` (or sign in via the tray app) and enable **MagicDNS** + **HTTPS Certificates** under **DNS** in the Tailscale Admin Console. |
| `Funnel not available` / cert rate limit | All | Tailscale v1.38.3+ is required. Add the `funnel` node attribute under **Access controls**, use HTTPS port `443`, `8443`, or `10000`, allow up to ~10 min for public DNS propagation, and avoid toggling HTTPS certs repeatedly (Let's Encrypt limit can require ~34h). |
| `ConflictRefused` / `refusing to escalate to public Funnel` | All | Another service owns that Tailscale HTTPS port. Pick `8443` or `10000`, inspect `tailscale serve status`, or pass `--tunnel-force-overwrite` (foreign private `Serve` mappings are never escalated to public `Funnel`). |
| Slow DNS or Wi-Fi lag while Tailscale Funnel is on | Windows / All | Run `tailscale set --accept-dns=false` (does not affect Funnel). On Windows, also run `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4 -InterfaceMetric 100`, repeat for `IPv6`, and run `ipconfig /flushdns` in an Administrator PowerShell so Tailscale's lower metric (`5`) does not hijack local DNS. |
| `MCP server '...' initialize timed out` | All | Test the `stdio` command standalone (timeout is 20s). On Windows, `npx`/`npm`/`uvx`/`bunx`/`.cmd`/`.bat` are automatically wrapped with `cmd /c`. |
| `HTTP 401` on `/{token}/mcp` or `?token=` | All | Use the path token, `Authorization: Bearer <token>`, or `X-Api-Key`. Query strings (`?token=`) accept short-lived `omni1.*` tokens only by default (`server.mcp_allow_legacy_query_master_token: false`). |

</details>

---

## Services and Ports

| Mark | Service | Address | Purpose |
| :---: | :--- | :--- | :--- |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Gemini Omni general logo"> | **LLM Gateway** | `http://127.0.0.1:8081` | OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`, `/v1/messages/count_tokens`), Google (`/v1beta/models`), and `/v1/agent/run` endpoints with multi-account pooling, 429/401 failover, and up to 6 image attachments per request. |
| <img src="assets/brand/mcp-logo.svg" width="28" height="28" alt="Gemini Omni MCP server logo"> | **PC MCP Server** | `http://127.0.0.1:8767` | Streamable HTTP (`/mcp`, `/{token}/mcp`), SSE (`/sse`, `/{token}/sse`), icon metadata (`/logo.png`), and minimal unauthenticated `/health` for local PC tools and external MCP plugins. |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Gemini Omni Admin SPA logo"> | **Admin SPA & Agent** | `http://127.0.0.1:8768` | Localhost-only dashboard (assets embedded in the binary via `rust-embed`) for routing, usage limits, plugins, skills, access scope, approvals, undo snapshots, and local agent chat. |
| <img src="assets/brand/extension-logo.svg" width="28" height="28" alt="Gemini Omni Cookie Sync extension logo"> | **Cookie Sync Extension** | `extension/` (MV3) | Chromium extension (`v3.0.0`) that syncs multi-account Google session cookies, XSRF tokens, and detected Gemini model tiers directly to `127.0.0.1:8768`. |

## Architecture

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/architecture-light.svg">
    <img src="assets/readme/architecture-light.svg" alt="Gemini Omni 7-Crate Workspace Architecture" width="100%">
  </picture>
</p>

The workspace contains 7 crates: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills`, and `omni-tools`.

## CLI Commands

| Command | Summary |
| :--- | :--- |
| `serve` | Start Gateway (`:8081`), MCP (`:8767`), and Admin (`:8768`) in one daemon |
| `doctor` | Check runtime readiness, SQLite FTS5, and local AGY skill roots (`--json`, `--live-probe`) |
| `status` | Print daemon readiness and version (`--json`) |
| `skills` | Sync and query indexed AGY / Open Agent Skills in SQLite FTS5 (`sync`, `search`) |
| `plugins` | Discover, enable, disable, and sync external plugins (REA, `rust-anything`, AGY, Claude) |
| `models` | Inspect or sync per-account Gemini Web models into `omni.db` (`sync`, `list`) |
| `tunnel` | Inspect or stop the Tailscale or Cloudflare MCP tunnel (`status`, `stop`) |
| `autostart` | Manage Windows boot auto-startup including Tailscale Funnel (`status`, `enable`, `disable`) |
| `mcp-token` | Mint a short-lived stateless HMAC TTL token (`omni1.*`, `full` or `readonly`, optional `--ip`) |
| `cdp-login` | Open an isolated Chromium login window via CDP (`--account <id>`) |
| `connect` | Generate, write, or remove client configs (`gemini`, `claude`, `opencode`, `codex`, `cursor`, or `all`) |
| `launch` | Start `claude` or `agy` in an isolated Gemini Omni env without changing global settings (`--dry-run` supported) |
| `relay` | Install tier-aware subagent relay files for `antigravity` or `claude` |

## API Gateway Usage

Starting in `v0.6.1`, `:8081` is **fail-closed by default**: when `gateway.api_keys` is empty, `gateway.allow_unauthenticated_localhost` stays `false`, so clients must send the token from `secret-token.txt` (or explicitly set `gateway.allow_unauthenticated_localhost = true` in `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Hello"}]}'
```

<details>
<summary>OpenAI Python SDK &amp; Google Gemini API examples</summary>

```python
from pathlib import Path
from openai import OpenAI

api_key = Path("secret-token.txt").read_text().strip()
client = OpenAI(base_url="http://127.0.0.1:8081/v1", api_key=api_key)
resp = client.chat.completions.create(
    model="gemini-4-neon@think=medium",
    messages=[{"role": "user", "content": "Summarize the current workspace."}],
)
print(resp.choices[0].message.content)
```

For Gemini-style clients, point the base URL to `http://127.0.0.1:8081` and call `/v1beta/models/{model}:generateContent` with `x-goog-api-key`.

</details>

## Security and Maintenance

- **MCP access control:** Scoped HMAC-SHA256 TTL tokens (`omni1.*`, `readonly` or `full`, optional IP binding), rightmost valid `X-Forwarded-For` parsing only when the direct TCP peer is loopback (`127.0.0.1` or `::1`), strict `Origin` CORS handling, and `Fail2BanStore`.
- **Fail-closed auth and atomic rotation:** Admin TOTP rejects login with HTTP `503` if enabled while `admin-totp.txt` is missing or empty. Emergency rotation atomically rewrites tokens and refreshes `SecretScrubber`.
- **Path and tool controls:** Protected OS directories (`C:\Windows`, `C:\Program Files`, `/etc`, `/usr`) and secret files (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`, `config.json`, `omni.db`) are blocked. Destructive tools require approval and record undo snapshots, while `SecretScrubber` redacts tokens from logs and tool outputs.

<details>
<summary>Brand Assets &amp; Visual Identity (<code>assets/brand/</code>)</summary>

All icons and social banners follow the repository design system ([`design.md`](design.md) and [`assets/brand/DESIGN_PHILOSOPHY.md`](assets/brand/DESIGN_PHILOSOPHY.md)): Obsidian (`#13161D`), Warm Paper (`#F4F5F7`), Terracotta (`#C2410C` / `#EA580C`), Teal (`#0F766E` / `#14B8A6`), and Amber (`#B45309` / `#F59E0B`).

| Asset | Source & Export | Synced Targets |
| :--- | :--- | :--- |
| **General Logo** | [`assets/brand/logo.svg`](assets/brand/logo.svg), [`logo.png`](assets/brand/logo.png) | `web/logo.png` (128px), `web/favicon.png` (32px) |
| **MCP Server Logo** | [`assets/brand/mcp-logo.svg`](assets/brand/mcp-logo.svg), [`mcp-logo.png`](assets/brand/mcp-logo.png) | `web/mcp-logo.png` (served by `mcp.rs` at `/logo.png`) |
| **Extension Logo** | [`assets/brand/extension-logo.svg`](assets/brand/extension-logo.svg), [`extension-logo.png`](assets/brand/extension-logo.png) | `extension/icons/icon{16,32,48,128}.png` |
| **Repository Banner** | [`assets/brand/banner.png`](assets/brand/banner.png) (1600x480) | GitHub social preview and release notes |

<p align="center">
  <img src="assets/brand/banner.png" alt="Gemini Omni editorial repository banner" width="100%">
</p>

</details>

## Acknowledgements

Gemini Omni is inspired by these two open-source projects:

- [AmajinXLab/gemini-pc-agent](https://github.com/AmajinXLab/gemini-pc-agent)
- [Sophomoresty/gemini-web2api](https://github.com/Sophomoresty/gemini-web2api)

## License

Licensed under the [MIT License](LICENSE).
