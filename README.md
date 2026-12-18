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

> **Platform & Terms Notice:** Gemini Omni targets **Windows first** (`win32job`, `uiautomation`, PowerShell lifecycle scripts). The Web2API gateway sends requests using browser session cookies; use it responsibly and at your own risk regarding upstream Terms of Service.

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

## Quickstart

Requires the Rust toolchain (`cargo`) on Windows.

```powershell
# 1. Build release binary
cargo build --release

# 2. Start detached daemon (local only)
.\scripts\start.ps1

# Or expose MCP publicly via Tailscale Funnel (:8443)
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Check status, process RSS, and diagnostics
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json

# 4. Stop daemon
.\scripts\start.ps1 -Stop
```

By default, `.\scripts\start.ps1` uses the repository root as its data directory (override with `-DataDir`). Open `http://127.0.0.1:8768/` and sign in with the token in `admin-token.txt` (generated on first run in the data directory alongside `secret-token.txt`).

## Services & Ports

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
| `skills` | Sync and query indexed AGY / Open Agent Skills in SQLite FTS5 |
| `plugins` | Discover, enable, disable, and sync external plugins (REA, rust-anything, AGY, Claude) |
| `models` | Inspect or sync per-account Gemini Web models into `omni.db` |
| `tunnel` | Inspect or stop the Tailscale or Cloudflare MCP tunnel |
| `mcp-token` | Mint a short-lived stateless HMAC TTL token (`omni1.*`, `full` or `readonly`, optional `--ip`) |
| `cdp-login` | Open an isolated Chromium login window via CDP (`--account <id>`) |
| `connect` | Generate, write, or remove client configs (`claude`, `opencode`, `codex`, `cursor`, or `all`) |
| `launch` | Start `claude` or `agy` in an isolated Gemini Omni env without changing global settings (`--dry-run` supported) |
| `relay` | Install tier-aware subagent relay files for `antigravity` or `claude` |

## API Gateway Usage (`:8081`)

Starting in `v0.6.1`, `:8081` is **fail-closed by default**: when `gateway.api_keys` is empty, `gateway.allow_unauthenticated_localhost` stays `false`, so clients must send the token from `secret-token.txt` (or explicitly set `gateway.allow_unauthenticated_localhost = true` in `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Hello"}]}'
```

<details>
<summary>OpenAI Python SDK &amp; Google Gemini CLI examples</summary>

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

## Multi-Account & Cookie Sync (`extension/`)

1. Open `chrome://extensions` (or `brave://extensions`) and enable **Developer mode**.
2. Click **Load unpacked** and select the `extension/` folder.
3. Sign in to `https://gemini.google.com/app`, open the **Gemini Omni Sync** popup, paste the token from `admin-token.txt`, and click **Sync to Gemini Omni**.

## Security & Maintenance

- **MCP access control:** Scoped HMAC-SHA256 TTL tokens (`omni1.*`, `readonly` or `full`, optional IP binding), rightmost valid `X-Forwarded-For` parsing only when the direct TCP peer is loopback (`127.0.0.1` or `::1`), strict `Origin` CORS handling, and `Fail2BanStore`.
- **Fail-closed auth and atomic rotation:** Admin TOTP rejects login with HTTP `503` if enabled while `admin-totp.txt` is missing or empty. Emergency rotation atomically rewrites tokens and refreshes `SecretScrubber`.
- **Path and tool controls:** Protected OS directories and secret files (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`) are blocked. Destructive tools require approval and record undo snapshots, while `SecretScrubber` redacts tokens from logs and tool outputs.
- **SQLite maintenance:** `omni.db` runs in WAL mode with `PRAGMA auto_vacuum = INCREMENTAL`. Trigger compaction and full freelist reclamation on demand:

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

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
