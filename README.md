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
  <img src="https://img.shields.io/badge/version-0.6.1-0F766E?style=flat-square" alt="Version 0.6.1">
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

- [Dashboard Preview](#dashboard-preview)
- [Capabilities](#capabilities)
- [OS Compatibility Matrix](#os-compatibility-matrix)
- [Installation Guide (Zero to Advanced)](#installation-guide-zero-to-advanced)
  - [Level 1: Beginner (From Zero)](#level-1-beginner-from-zero)
  - [Level 2: Intermediate (AI Clients, Multi-Account, Tunnels, Autostart)](#level-2-intermediate-ai-clients-multi-account-tunnels-autostart)
  - [Level 3: Advanced (Feature Flags, Zero-Trust MCP, Env Vars, Operations)](#level-3-advanced-feature-flags-zero-trust-mcp-env-vars-operations)
  - [Installation Troubleshooting](#installation-troubleshooting)
- [Services and Ports](#services-and-ports)
- [Architecture](#architecture)
- [CLI Commands](#cli-commands)
- [API Gateway Usage](#api-gateway-usage)
- [Security and Maintenance](#security-and-maintenance)
- [License](#license)

## Dashboard Preview

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Gemini Omni local Admin SPA dashboard (sanitized demo data)" width="100%">
</p>

<sub>Static screenshot rendered against sanitized demo telemetry in dark mode: multi-account pool cards, 24h traffic chart, RAM/CPU/skills KPIs, and tunnel status.</sub>

## Capabilities

- **68 built-in local PC tools** across 14 categories (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context`, and `Skills`).
- **Multi-account pooling and failover** with tier labels, priority routing, 429/401 cooldown recovery, soft hourly/daily limits, and browser extension cookie sync.
- **External MCP plugin hub** with progressive `SKILL.md` discovery backed by SQLite FTS5 (`porter unicode61` and `trigram`).
- **Fail-closed defaults in `v0.6.1`:** scoped HMAC TTL tokens (`omni1.*`), rightmost `X-Forwarded-For` parsing on loopback proxies, blocked OS/secret paths, approval queue, undo snapshots, and `SecretScrubber` redaction.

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

## Installation Guide (Zero to Advanced)

Pick the starting point that matches your background:

| Track | Who It Is For | What You Will Finish With |
| :--- | :--- | :--- |
| **[Level 1: Beginner](#level-1-beginner-from-zero)** | First time compiling Rust or running a local daemon | Installed toolchain, compiled binary, running daemon, 1 linked Google Gemini account, working Admin dashboard |
| **[Level 2: Intermediate](#level-2-intermediate-ai-clients-multi-account-tunnels-autostart)** | Daily users of Claude Code, Cursor, OpenCode, Codex, or remote setups | Auto-wired AI clients, multi-account failover pool, Tailscale/Cloudflare tunnel, OS autostart on login |
| **[Level 3: Advanced](#level-3-advanced-feature-flags-zero-trust-mcp-env-vars-operations)** | Power users, server admins, security-hardened workflows | Custom Cargo feature builds, Zero-Trust IP-bound HMAC tokens (`omni1.*`), env vars, staged upgrades, SQLite vacuum |

### Level 1: Beginner (From Zero)

Every command below assumes a fresh machine with no Rust or Git installed yet.

#### Step 0: Install Prerequisites (Choose Your OS)

Gemini Omni uses **Rust Edition 2024**, which requires **Rust 1.85 or newer** (`rustc --version`).

<details open>
<summary><strong>Windows 10 / 11 (Recommended)</strong></summary>

1. Open **PowerShell** (press `Win`, type `PowerShell`, click **Windows PowerShell** or **Terminal**).
2. Install **Git** and **Rustup**:
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
3. Install the **Microsoft C++ Build Tools** (required by Rust on Windows to link `.exe` binaries):
   - Download [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), run the installer, check **Desktop development with C++**, and finish installation.
   - Or install via `winget`:
     ```powershell
     winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```
4. **Close and reopen PowerShell**, then confirm your tools work:
   ```powershell
   git --version
   rustc --version
   cargo --version
   ```
   Make sure `rustc --version` prints `1.85.0` or higher. If you already had an older Rust install, update it with `rustup update stable`.

</details>

<details>
<summary><strong>macOS (Apple Silicon &amp; Intel)</strong></summary>

1. Open **Terminal** (`Cmd + Space`, type `Terminal`, press Enter).
2. Install **Xcode Command Line Tools** (includes `git` and the C linker):
   ```bash
   xcode-select --install
   ```
3. Install **Rust** via `rustup`:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
4. Verify installation (`rustc` must be `1.85.0` or higher):
   ```bash
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>Linux Desktop (Ubuntu/Debian, Fedora, Arch)</strong></summary>

1. Install Git, a C compiler, `pkg-config`, and GTK/X11 headers required by the default `tray` and GUI crates:
   ```bash
   # Ubuntu / Debian
   sudo apt update
   sudo apt install -y git build-essential pkg-config libgtk-3-dev libayatana-appindicator3-dev libxdo-dev

   # Fedora
   sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel

   # Arch Linux
   sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool
   ```
2. Install **Rust** via `rustup`:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
3. Verify installation (`rustc` must be `1.85.0` or higher):
   ```bash
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>Linux Headless / VPS (No Desktop GUI)</strong></summary>

1. Install only Git and a C compiler (SQLite is bundled inside `rusqlite`, so no external SQLite library is needed):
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
   Remember to use `--no-default-features` in Step 1 so Cargo skips desktop tray dependencies.

</details>

#### Step 1: Clone and Compile Gemini Omni

Download the repository and build the optimized release binary. The first build compiles all 7 Rust crates plus the embedded Admin dashboard and takes roughly 2 to 5 minutes depending on your CPU.

**Windows (PowerShell):**

```powershell
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```

Resulting binary: `.\target\release\gemini-omni.exe`

**macOS / Linux Desktop (Bash / Zsh):**

```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```

Resulting binary: `./target/release/gemini-omni`

**Linux Headless / VPS (Minimal build without tray/CDP/Telegram):**

```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release --no-default-features
```

Resulting binary: `./target/release/gemini-omni`

#### Step 2: Start the Daemon for the First Time

**Windows (Recommended background daemon via `start.ps1`):**

```powershell
# Start in the background (local-only mode)
.\scripts\start.ps1

# Check whether it is running, PID, and RAM usage
.\scripts\start.ps1 -Status

# Stop the background daemon anytime
.\scripts\start.ps1 -Stop
```

> If Windows blocks `.ps1` execution, run: `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`

**macOS / Linux (or Windows foreground testing):**

```bash
# Run directly in the terminal (Ctrl+C to stop)
./target/release/gemini-omni serve
```

When Gemini Omni starts for the first time, it initializes these files in your data directory (the repository folder by default):

| Generated File | Purpose | Keep Private? |
| :--- | :--- | :--- |
| `config.json` | Ports, routing strategy, security allowlists/denylists, tunnel settings | Local config |
| `omni.db` | Local SQLite database (WAL mode): accounts, model catalog, FTS5 skill index, telemetry | Yes |
| `admin-token.txt` | Login token for the Admin Dashboard (`http://127.0.0.1:8768/`) and Cookie Sync extension | **Yes (Secret)** |
| `secret-token.txt` | Master Bearer token for LLM Gateway (`:8081`) and MCP Server (`:8767`) | **Yes (Secret)** |

#### Step 3: Link Your First Google Gemini Account

Gemini Omni routes LLM requests through your active Google Gemini Web session. Pick **Option A** (easiest on desktop) or **Option B** (built-in CLI browser login).

**Option A: Browser Extension (`extension/`)**

1. Open your Chromium-based browser and go to `chrome://extensions` (Chrome), `brave://extensions` (Brave), or `edge://extensions` (Edge).
2. Turn ON **Developer mode** (toggle in the top-right corner).
3. Click **Load unpacked** and select the `extension` folder inside your `gemini-omni` directory.
4. Open [https://gemini.google.com/app](https://gemini.google.com/app) in a tab and sign in to your Google account.
5. Click the **Gemini Omni Cookie Sync** extension icon in the browser toolbar.
6. Open `admin-token.txt` from your `gemini-omni` folder, copy the entire token string, and paste it into the **Admin Token** box in the popup.
7. Optional: enter an **Account Label** (for example `Primary`), then click **Sync to Gemini Omni**. Wait until the status box confirms the sync succeeded.

**Option B: Built-in CDP Login (No Extension Needed)**

Run this from your `gemini-omni` directory (requires Chrome, Brave, Edge, or Chromium installed):

```powershell
# Windows
.\target\release\gemini-omni.exe cdp-login --account main --label "Primary"
```

```bash
# macOS / Linux
./target/release/gemini-omni cdp-login --account main --label "Primary"
```

An isolated browser window opens `https://gemini.google.com/app`. Sign in to Google normally; as soon as Gemini Omni detects authenticated session cookies, it saves them into `omni.db` and closes the session.

#### Step 4: Open the Admin Dashboard and Verify Everything Works

1. Open `http://127.0.0.1:8768/` in your browser.
2. Paste the token from `admin-token.txt` to sign in. You should see your synced account and live system metrics.
3. Run the built-in health checks and sync your account's unlocked Gemini model list:

```powershell
# Windows
.\target\release\gemini-omni.exe status --json
.\target\release\gemini-omni.exe doctor --json
.\target\release\gemini-omni.exe models sync
```

```bash
# macOS / Linux
./target/release/gemini-omni status --json
./target/release/gemini-omni doctor --json
./target/release/gemini-omni models sync
```

To run a full end-to-end live chat verification against your synced account, add `--live-probe`:

```bash
./target/release/gemini-omni doctor --live-probe
```

---

### Level 2: Intermediate (AI Clients, Multi-Account, Tunnels, Autostart)

Once the daemon is running and at least one Google account is synced, wire your daily tools into Gemini Omni.

#### 1. Auto-Connect Claude Code, OpenCode, Codex, and Cursor (`connect`)

`connect` inspects your local config and generates or merges both the LLM Gateway (`:8081`) and MCP Server (`:8767`) entries automatically. Secrets are redacted in terminal previews unless you pass `--show-secrets`.

```bash
# Preview generated configs for all supported clients (safe, read-only)
./target/release/gemini-omni connect all

# Write directly to a single client (claude | opencode | codex | cursor | all)
./target/release/gemini-omni connect claude --write
./target/release/gemini-omni connect cursor --write
./target/release/gemini-omni connect opencode --write
./target/release/gemini-omni connect codex --write

# Remove Gemini Omni entries cleanly if you want to revert
./target/release/gemini-omni connect claude --remove
```

*(On Windows, replace `./target/release/gemini-omni` with `.\target\release\gemini-omni.exe`.)*

#### 2. Isolated Client Launches and Subagent Relays (`launch` and `relay`)

If you do not want to edit global user configs, launch `claude` or `agy` inside a temporary Gemini Omni environment:

```bash
# Inspect exact environment variables first without starting the client
./target/release/gemini-omni launch claude --dry-run

# Launch Claude Code or Antigravity wired to local Gemini Omni
./target/release/gemini-omni launch claude
./target/release/gemini-omni launch agy
```

Install dynamic tier-aware subagent relay files into `~/.gemini/antigravity/skills` or `~/.claude/agents`:

```bash
./target/release/gemini-omni relay install --target antigravity
./target/release/gemini-omni relay install --target claude
```

#### 3. Multi-Account Pooling and Failover

Add 2 or more Google accounts so Gemini Omni can fail over automatically when one account hits rate limits (`429`) or expires (`401`):

- **Via Extension:** Sign in to Gemini across multiple browser profiles/tabs and click **Sync to Gemini Omni** on each (or **Sync All Tabs**).
- **Via CLI:** Run `cdp-login` with a distinct `--account` ID for each account:
  ```bash
  ./target/release/gemini-omni cdp-login --account backup1 --label "Work Backup"
  ./target/release/gemini-omni models sync
  ```
- **Configure routing** in the Admin SPA (`http://127.0.0.1:8768/`) or `config.json` under `gateway.routing_strategy`:
  - `priority_failover` (default): Uses highest-priority healthy account, fails over on 429/401 cooldown.
  - `round_robin`: Rotates requests across healthy accounts.
  - `pinned`: Locks traffic to `gateway.pinned_account_id`.

#### 4. Remote MCP Access via Tailscale or Cloudflare Tunnel

Expose your local MCP server (`:8767`) securely over HTTPS so cloud AI clients or remote machines can reach your local PC tools.

- **Tailscale (Private tailnet via Serve, or Public HTTPS via Funnel on port `443`, `8443`, or `10000`):**
  Requires the `tailscale` CLI installed and signed in.
  ```powershell
  # Windows: Private (tailnet devices only)
  .\scripts\start.ps1 -Tunnel tailscale -Expose private

  # Windows: Public HTTPS via Tailscale Funnel (:8443)
  .\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443
  ```
  ```bash
  # macOS / Linux
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
  ```
- **Cloudflare Quick Tunnel:**
  Requires `cloudflared` in your `PATH`.
  ```bash
  ./target/release/gemini-omni serve --tunnel cloudflare
  ```
- **Inspect or stop an active tunnel:**
  ```bash
  ./target/release/gemini-omni tunnel status --json
  ./target/release/gemini-omni tunnel stop
  ```
  When a tunnel is active, Gemini Omni writes the full MCP URL to `public-url.txt`.

#### 5. Autostart on Login (Windows, macOS, Linux)

<details>
<summary><strong>Windows: Startup Folder Shortcut (Built-in Script)</strong></summary>

```powershell
# Enable hidden autostart shortcut (%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\GeminiOmni.lnk)
.\scripts\install-autostart.ps1 -Enable

# Remove autostart shortcut
.\scripts\install-autostart.ps1 -Disable
```

</details>

<details>
<summary><strong>macOS: launchd User Agent</strong></summary>

Save the following as `~/Library/LaunchAgents/com.gemini-omni.plist` (replace `/path/to/gemini-omni` with your actual absolute path):

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>com.gemini-omni</string>
  <key>ProgramArguments</key>
  <array>
    <string>/path/to/gemini-omni/target/release/gemini-omni</string>
    <string>serve</string>
    <string>--data-dir</string>
    <string>/path/to/gemini-omni</string>
  </array>
  <key>WorkingDirectory</key>
  <string>/path/to/gemini-omni</string>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <true/>
  <key>StandardOutPath</key>
  <string>/path/to/gemini-omni/logs/launchd.out.log</string>
  <key>StandardErrorPath</key>
  <string>/path/to/gemini-omni/logs/launchd.err.log</string>
</dict>
</plist>
```

Load or unload the service:

```bash
mkdir -p /path/to/gemini-omni/logs
launchctl load -w ~/Library/LaunchAgents/com.gemini-omni.plist
# To stop and disable:
launchctl unload -w ~/Library/LaunchAgents/com.gemini-omni.plist
```

</details>

<details>
<summary><strong>Linux: systemd User Service</strong></summary>

Create `~/.config/systemd/user/gemini-omni.service` (replace `/path/to/gemini-omni` with your absolute path):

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

Enable and manage it:

```bash
systemctl --user daemon-reload
systemctl --user enable --now gemini-omni
systemctl --user status gemini-omni
journalctl --user -u gemini-omni -f
```

For headless VPS machines where you want the service to stay alive after SSH logout, run `loginctl enable-linger "$USER"`.

</details>

---

### Level 3: Advanced (Feature Flags, Zero-Trust MCP, Env Vars, Operations)

#### 1. Cargo Feature Flags (Tailored Builds)

`Cargo.toml` defines three optional compile-time features (`default = ["cdp-browser", "tray", "telegram"]`):

| Feature | Default | Purpose |
| :--- | :--- | :--- |
| `cdp-browser` | Enabled | Chromium DevTools Protocol automation tools (`omni-tools/cdp-browser`) |
| `tray` | Enabled | Native system tray icon (`tray-icon` + `image`) |
| `telegram` | Enabled | Optional Telegram bot bridge (also requires `features.telegram_enabled = true` in `config.json`) |

Build combinations:

```bash
# Headless VPS / minimal binary (Gateway + MCP + Admin + SQLite FTS5 only)
cargo build --release --no-default-features

# Headless VPS + Telegram bridge
cargo build --release --no-default-features --features telegram

# Desktop without system tray icon (avoids GTK3/AppIndicator on Linux)
cargo build --release --no-default-features --features cdp-browser
```

#### 2. Custom Data Directory, Ports, and `serve` Flags

You can run isolated environments (for example staging vs production) by pointing `--data-dir` and ports to separate locations:

```bash
./target/release/gemini-omni serve \
  --data-dir /srv/gemini-omni-prod \
  --gateway-port 8081 \
  --mcp-port 8767 \
  --admin-port 8768 \
  --tunnel tailscale \
  --tunnel-expose public \
  --tunnel-https-port 8443 \
  --tunnel-force-overwrite
```

Config validation guarantees:
- `admin.host` is locked to `127.0.0.1` (`ConfigError::InvalidAdminHost`), preventing accidental LAN/WAN exposure of the Admin SPA.
- Port collisions across enabled services (`gateway`, `server`, `admin`) fail fast at startup (`ConfigError::PortCollision`).
- Tailscale HTTPS port must be `443`, `8443`, or `10000`.

#### 3. Zero-Trust Scoped HMAC TTL Tokens (`mcp-token`)

Instead of pasting your long-lived `secret-token.txt` into third-party clients, mint short-lived stateless HMAC-SHA256 tokens (`omni1.*`) restricted by scope and optional exact client IP:

```bash
# Read-only MCP token valid for 30 minutes
./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json

# Full-access MCP token valid for 2 hours, bound to one IPv4/IPv6 address
./target/release/gemini-omni mcp-token --ttl 2h --scope full --ip 203.0.113.10 --json
```

Supported TTL units: seconds (`90s`), minutes (`30m`), hours (`2h`), days (`1d`).

#### 4. Skills Indexing and External MCP Plugin Hub

Index local `SKILL.md` directories into SQLite FTS5 (`porter unicode61` + `trigram` RRF) and manage discovered external plugins (REA, `rust-anything`, AGY, Claude):

```bash
# Sync and query local skills
./target/release/gemini-omni skills sync --json
./target/release/gemini-omni skills search "readme audit" --limit 5

# Discover, enable, disable, and sync external MCP plugins
./target/release/gemini-omni plugins list --json
./target/release/gemini-omni plugins enable <plugin-id>
./target/release/gemini-omni plugins sync --json
```

#### 5. Environment Variables Reference

Every environment variable read directly by the daemon:

| Variable | Component | Purpose |
| :--- | :--- | :--- |
| `OMNI_CDP_BROWSER_BIN` | `omni-gemini` | Explicit path to Chrome, Brave, Edge, or Chromium binary for `cdp-login` and headless cookie renewal |
| `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS` | `omni-server` | Override background SQLite maintenance interval in seconds |
| `GEMINI_OMNI_TELEGRAM_TOKEN` | `omni-server` (`telegram`) | Telegram Bot API token when `features.telegram_enabled = true` |
| `GEMINI_OMNI_TELEGRAM_CHATS` | `omni-server` (`telegram`) | Comma-separated allowlisted Telegram chat IDs |
| `GEMINI_OMNI_LOOPBACK_UPSTREAM` | `omni-gemini` | Loopback upstream override for local gateway testing and mocking |

#### 6. Staged Binary Upgrades and SQLite Maintenance

- **Windows staged swap (`scripts/swap-restart.ps1`):** Copies a newly built binary from `target-staging\release\gemini-omni.exe` over `target\release\gemini-omni.exe` (saving `gemini-omni.exe.bak`), restarts the daemon with Tailscale Funnel `:8443`, and triggers `models sync`.
- **Windows production cutover (`scripts/cutover-to-prod.ps1`):** Copies release artifacts from `-SourceDir` to `-ProdDir` with dry-run (`-WhatIf`) and `-SkipRestart` support.
- **SQLite WAL compaction:** `omni.db` runs in WAL mode with `PRAGMA auto_vacuum = INCREMENTAL`. Trigger manual compaction and freelist reclamation anytime:

```powershell
# Windows (PowerShell)
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

```bash
# macOS / Linux (curl)
curl -X POST "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" \
  -H "x-admin-token: $(cat admin-token.txt)"
```

---

### Installation Troubleshooting

<details>
<summary><strong>Common Setup Issues by OS (Click to Expand)</strong></summary>

| Issue | OS | Fix |
| :--- | :--- | :--- |
| `error: feature edition2024 is required` | All | Your Rust toolchain is older than 1.85. Run `rustup update stable` and verify `rustc --version`. |
| `linker 'link.exe' not found` | Windows | Install Visual Studio Build Tools with the **Desktop development with C++** workload, then reopen PowerShell. |
| `running scripts is disabled on this system` | Windows | Run `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1` or run `.\target\release\gemini-omni.exe serve`. |
| `HTTP 401 Unauthorized` on `:8081` | All | Since `v0.6.1`, `:8081` is fail-closed by default. Pass `Authorization: Bearer <secret-token.txt>` or explicitly set `"allow_unauthenticated_localhost": true` under `"gateway"` in `config.json`. |
| `No Chrome/Brave/Edge binary found` | All | Install a Chromium-based browser or set `OMNI_CDP_BROWSER_BIN` to the full path of your browser binary. |
| Screenshot or mouse/keyboard tools fail | macOS | Open **System Settings -> Privacy & Security** and grant **Screen Recording** and **Accessibility** permission to your terminal or binary. |
| Build fails on `gtk-sys` / `libappindicator` | Linux | Install `libgtk-3-dev libayatana-appindicator3-dev` (Ubuntu/Debian) or compile without the tray feature: `cargo build --release --no-default-features --features cdp-browser`. |
| Linking cookies on a Headless Linux VPS | Linux | Forward port `8768` from your local desktop (`ssh -L 8768:127.0.0.1:8768 user@vps`), then run the Cookie Sync browser extension locally pointing at `127.0.0.1:8768` using the VPS's `admin-token.txt`. |
| `PortCollision` or `address already in use` | All | Another process occupies `:8081`, `:8767`, or `:8768`. Stop existing instances (`.\scripts\start.ps1 -Stop`) or pass `--gateway-port`, `--mcp-port`, `--admin-port`. |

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
| `mcp-token` | Mint a short-lived stateless HMAC TTL token (`omni1.*`, `full` or `readonly`, optional `--ip`) |
| `cdp-login` | Open an isolated Chromium login window via CDP (`--account <id>`) |
| `connect` | Generate, write, or remove client configs (`claude`, `opencode`, `codex`, `cursor`, or `all`) |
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

| Asset | Source &amp; Export | Synced Targets |
| :--- | :--- | :--- |
| **General Logo** | [`assets/brand/logo.svg`](assets/brand/logo.svg), [`logo.png`](assets/brand/logo.png) | `web/logo.png` (128px), `web/favicon.png` (32px) |
| **MCP Server Logo** | [`assets/brand/mcp-logo.svg`](assets/brand/mcp-logo.svg), [`mcp-logo.png`](assets/brand/mcp-logo.png) | `web/mcp-logo.png` (served by `mcp.rs` at `/logo.png`) |
| **Extension Logo** | [`assets/brand/extension-logo.svg`](assets/brand/extension-logo.svg), [`extension-logo.png`](assets/brand/extension-logo.png) | `extension/icons/icon{16,32,48,128}.png` |
| **Repository Banner** | [`assets/brand/banner.png`](assets/brand/banner.png) (1600x480) | GitHub social preview and release notes |

<p align="center">
  <img src="assets/brand/banner.png" alt="Gemini Omni editorial repository banner" width="100%">
</p>

</details>

## License

Licensed under the [MIT License](LICENSE).
