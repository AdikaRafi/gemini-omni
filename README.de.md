<p align="center">
  <img src="assets/readme/hero.svg" alt="Gemini Omni: Einheitlicher Rust-Daemon für LLM-Gateway, gehärteten PC-MCP-Server und Admin-SPA" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="CI Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="MIT Lizenz"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange?style=flat-square" alt="Rust Edition 2024">
  <img src="https://img.shields.io/badge/version-0.6.1-brightgreen?style=flat-square" alt="Version 0.6.1">
</p>

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.id.md">Bahasa Indonesia</a> |
  <strong>Deutsch</strong> |
  <a href="README.fr.md">Français</a> |
  <a href="README.es.md">Español</a>
</p>

**Gemini Omni** ist ein einzelner ressourcenschonender Rust-Daemon (`~17 MB` Idle-RSS), der ein Gemini Web2API Gateway (`:8081`), einen gehärteten PC-MCP-Server (`:8767`) mit Tailscale/Cloudflare-Tunneling, eine lokale Admin-SPA (`:8768`) und eine SQLite-FTS5-`SKILL.md`-Suche vereint.

> **Plattform- & Nutzungsbedingungen:** Gemini Omni ist **Windows-first** (`win32job`, `uiautomation`, PowerShell-Skripte). Das Web2API-Gateway nutzt Browser-Session-Cookies; die Nutzung erfolgt auf eigene Verantwortung gemäß den Nutzungsbedingungen des Anbieters.

## Schnellstart

Erfordert eine Rust-Toolchain (`cargo`) unter Windows:

```powershell
cargo build --release
.\scripts\start.ps1
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json
```

Das lokale Dashboard ist unter `http://127.0.0.1:8768/` erreichbar (Login mit dem Token aus `admin-token.txt`).

## Dienste & Ports

| Dienst | Adresse | Zweck |
| :--- | :--- | :--- |
| **LLM Gateway** | `http://127.0.0.1:8081` | OpenAI- (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic- (`/v1/messages`) und Google-kompatible (`/v1beta/models`) Endpunkte mit Multi-Account-Pool und 429/401-Failover. |
| **PC MCP Server** | `http://127.0.0.1:8767` | Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`) und minimales `/health` für lokale PC-Tools und externe MCP-Plugins. |
| **Admin SPA & Agent** | `http://127.0.0.1:8768` | Lokales Web-Dashboard für Routing, Nutzungslimits, Plugins, Skills, Zugriffsrechte, Freigaben und Undo-Snapshots. |

## API-Gateway-Nutzung (`:8081`)

Ab `v0.6.1` arbeitet `:8081` standardmäßig **fail-closed**: Wenn `gateway.api_keys` leer ist, muss das Token aus `secret-token.txt` übergeben werden (oder explizit `gateway.allow_unauthenticated_localhost = true` in `config.json` gesetzt werden).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Hallo"}]}'
```

## Lizenz

Lizenziert unter der [MIT-Lizenz](LICENSE).
