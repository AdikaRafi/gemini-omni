<p align="center">
  <img src="assets/readme/hero.svg" alt="Gemini Omni: Unified Rust Daemon for LLM Gateway, Hardened PC MCP Server, and Admin SPA" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="CI Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange?style=flat-square" alt="Rust Edition 2024">
  <img src="https://img.shields.io/badge/version-0.6.1-brightgreen?style=flat-square" alt="Version 0.6.1">
  <img src="https://img.shields.io/badge/platform-windows--first-0078D4?style=flat-square" alt="Windows-first">
</p>

<p align="center">
  <strong>English</strong> |
  <a href="README.id.md">Bahasa Indonesia</a> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.es.md">Español</a>
</p>

**Gemini Omni** is a single low-RAM Rust daemon (`~17 MB` idle RSS) combining a multi-account Gemini Web2API Gateway (`:8081`), a hardened PC MCP Server (`:8767`) with Tailscale/Cloudflare tunneling, an offline-first Admin SPA (`:8768`), and SQLite FTS5 `SKILL.md` discovery.

> **Platform & Terms Notice:** Gemini Omni is **Windows-first** (`win32job`, `uiautomation`, PowerShell lifecycle scripts). The Web2API gateway relies on browser session cookies; use it responsibly and at your own risk regarding upstream Terms of Service.

## Dashboard Preview

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Gemini Omni local Admin SPA dashboard (sanitized demo data)" width="100%">
</p>

<sub>Rendered offline against sanitized demo telemetry in dark mode — multi-account pool cards, 24h traffic chart, live RAM/CPU/skills KPIs, and tunnel status.</sub>

## Highlights

- **68 built-in local PC tools** across 14 categories (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context`, and `Skills`).
- **Multi-account pooling & failover** with tier labels, priority routing, 429/401 cooldown recovery, soft hourly/daily limits, and 1-click browser cookie sync.
- **External MCP plugin hub** with progressive `SKILL.md` discovery backed by SQLite FTS5 (`porter unicode61` + `trigram`).
- **Fail-closed security posture** by default in `v0.6.1`: scoped HMAC TTL tokens (`omni1.*`), rightmost `X-Forwarded-For` extraction, protected OS/secret paths, approval queue, undo snapshots, and live `SecretScrubber` redaction.

## Quickstart

Requires the Rust toolchain (`cargo`) on Windows.

```powershell
# 1. Build release binary
cargo build --release

# 2. Start detached daemon (local only)
.\scripts\start.ps1

# Or expose MCP publicly via Tailscale Funnel (:8443)
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Check status, RAM usage, and diagnostics
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json
```

Open `http://127.0.0.1:8768/` and sign in with the token in `admin-token.txt` (auto-generated on first run).

## Services & Ports

| Service | Address | Purpose |
| :--- | :--- | :--- |
| **LLM Gateway** | `http://127.0.0.1:8081` | OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`), and Google (`/v1beta/models`) endpoints with multi-account pooling, 429/401 failover, and up to 6 image attachments per request. |
| **PC MCP Server** | `http://127.0.0.1:8767` | Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`), and minimal `/health` for local PC tools and external MCP plugins. |
| **Admin SPA & Agent** | `http://127.0.0.1:8768` | Localhost-only dashboard for routing, usage limits, plugins, skills, access scope, approvals, undo snapshots, and local agent chat. |

## Architecture

<p align="center">
  <img src="assets/readme/architecture.svg" alt="Gemini Omni 7-Crate Workspace Architecture" width="100%">
</p>

The workspace is organized into 7 crates: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills`, and `omni-tools`.

## CLI Commands

| Command | Summary |
| :--- | :--- |
| `serve` | Start unified Gateway (`:8081`), MCP (`:8767`), and Admin (`:8768`) daemon |
| `doctor` / `status` | Check runtime readiness, SQLite FTS5, local skill roots, and daemon version |
| `skills` / `plugins` | Query indexed agent skills and manage external MCP plugins |
| `models` | Inspect or sync dynamic per-account Gemini Web models |
| `tunnel` | Inspect or stop the Tailscale / Cloudflare MCP tunnel |
| `mcp-token` | Mint a short-lived stateless HMAC TTL token (`omni1.*`) for MCP access |
| `cdp-login` | Open a one-time Chromium login window to save cookies via CDP |
| `connect` | Generate, write, or remove client configs (`claude`, `opencode`, `codex`, `cursor`) |
| `launch` / `relay` | Run isolated Claude Code / Antigravity sessions or install tier-aware relay agents |

## API Gateway Usage (`:8081`)

Starting in `v0.6.1`, `:8081` is **fail-closed by default**: when `gateway.api_keys` is empty, clients must pass the token from `secret-token.txt` (or explicitly set `gateway.allow_unauthenticated_localhost = true` in `config.json`).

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
3. Sign in to `https://gemini.google.com/app`, open **Gemini Omni Cookie Sync**, paste `admin-token.txt`, and click **1-Click Push to Gemini Omni**.

## Security & Maintenance

- **Zero-Trust MCP:** Scoped HMAC-SHA256 TTL tokens (`omni1.*`, `readonly` or `full`, optional IP binding), rightmost `X-Forwarded-For` extraction on loopback proxies, strict Host/Origin CORS, and `Fail2BanStore`.
- **Fail-Closed Auth & Atomic Rotation:** Admin TOTP refuses login (`503`) if enabled with a missing/empty secret; emergency rotation atomically rewrites tokens and refreshes `SecretScrubber` live.
- **Execution Guardrails:** Protected OS directories and secret files are blocked; destructive tools require approval and create undo snapshots; `SecretScrubber` redacts tokens in logs and tool outputs.
- **Storage Hygiene:** SQLite runs in WAL mode with `PRAGMA auto_vacuum = INCREMENTAL`. Trigger compaction and full freelist reclamation on demand:

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

## License

Licensed under the [MIT License](LICENSE).
