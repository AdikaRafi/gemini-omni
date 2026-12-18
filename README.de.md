<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/hero-light.svg">
    <img src="assets/readme/hero-light.svg" alt="Gemini Omni: Rust-Daemon für Gemini-Web2API-Gateway, lokalen PC-MCP-Server und Admin-SPA" width="100%">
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
  <a href="README.md">English</a> |
  <a href="README.id.md">Bahasa Indonesia</a> |
  <strong>Deutsch</strong> |
  <a href="README.fr.md">Français</a> |
  <a href="README.es.md">Español</a>
</p>

# Gemini Omni

**Gemini Omni** kompiliert zu einem einzelnen Rust-Daemon mit einem Multi-Account-Gemini-Web2API-Gateway (`:8081`), einem lokalen PC-MCP-Server (`:8767`) mit optionalem Tailscale- oder Cloudflare-Tunnel, einer per `rust-embed` ins Binary eingebetteten Admin-SPA (`:8768`) und SQLite-FTS5-Suche für `SKILL.md`.

> **Plattform- und Nutzungshinweis:** Gemini Omni ist auf **Windows** ausgerichtet (`win32job`, `uiautomation`, PowerShell-Skripte). Das Web2API-Gateway nutzt Browser-Sitzungscookies; Verwendung auf eigene Verantwortung unter Beachtung der Nutzungsbedingungen der Upstream-Dienste.

## Dashboard-Vorschau

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Lokale Admin-SPA von Gemini Omni (bereinigte Demodaten)" width="100%">
</p>

<sub>Statischer Screenshot mit bereinigten Demodaten im Dunkelmodus: Multi-Account-Pool-Karten, 24h-Traffic-Diagramm, RAM/CPU/Skills-KPIs und Tunnelstatus.</sub>

## Funktionen

- **68 integrierte lokale PC-Tools** in 14 Kategorien (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` und `Skills`).
- **Multi-Account-Pooling und Failover** mit Tier-Labels, Prioritäts-Routing, 429/401-Cooldown-Erholung, weichen Stunden-/Tageslimits und Cookie-Abgleich per Browser-Erweiterung.
- **Externer MCP-Plugin-Hub** mit gestufter `SKILL.md`-Suche auf Basis von SQLite FTS5 (`porter unicode61` und `trigram`).
- **Fail-Closed-Standards in `v0.6.1`:** bereichsgebundene HMAC-TTL-Tokens (`omni1.*`), Auswertung des ganz rechten `X-Forwarded-For`-Hops hinter Loopback-Proxys, gesperrte OS-/Geheimnispfade, Freigabe-Warteschlange, Undo-Snapshots und `SecretScrubber`-Schwärzung.

## Schnellstart

Erfordert die Rust-Toolchain (`cargo`) unter Windows.

```powershell
# 1. Release-Binary kompilieren
cargo build --release

# 2. Daemon im Hintergrund starten (nur lokal)
.\scripts\start.ps1

# Oder MCP öffentlich über Tailscale Funnel (:8443) bereitstellen
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Status, Prozess-RSS und Diagnose prüfen
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json

# 4. Daemon beenden
.\scripts\start.ps1 -Stop
```

Standardmäßig nutzt `.\scripts\start.ps1` das Repository-Stammverzeichnis als Datenverzeichnis (änderbar mit `-DataDir`). Öffne `http://127.0.0.1:8768/` und melde dich mit dem Token aus `admin-token.txt` an (wird beim ersten Start zusammen mit `secret-token.txt` im Datenverzeichnis erzeugt).

## Dienste & Ports

| Zeichen | Dienst | Adresse | Zweck |
| :---: | :--- | :--- | :--- |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Gemini Omni Hauptlogo"> | **LLM-Gateway** | `http://127.0.0.1:8081` | Endpunkte für OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`, `/v1/messages/count_tokens`), Google (`/v1beta/models`) sowie `/v1/agent/run` mit Multi-Account-Pooling, 429/401-Failover und bis zu 6 Bildanhängen pro Anfrage. |
| <img src="assets/brand/mcp-logo.svg" width="28" height="28" alt="Gemini Omni MCP-Server-Logo"> | **PC-MCP-Server** | `http://127.0.0.1:8767` | Streamable HTTP (`/mcp`, `/{token}/mcp`), SSE (`/sse`, `/{token}/sse`), Icon-Endpunkt (`/logo.png`) und ein minimales `/health` ohne Authentifizierung für lokale PC-Tools und externe MCP-Plugins. |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Gemini Omni Admin-SPA-Logo"> | **Admin-SPA & Agent** | `http://127.0.0.1:8768` | Nur über Localhost erreichbares Dashboard (Assets per `rust-embed` eingebettet) für Routing, Nutzungslimits, Plugins, Skills, Zugriffsrahmen, Freigaben, Undo-Snapshots und lokalen Agenten-Chat. |
| <img src="assets/brand/extension-logo.svg" width="28" height="28" alt="Gemini Omni Cookie-Sync-Erweiterungslogo"> | **Cookie-Sync-Erweiterung** | `extension/` (MV3) | Chromium-Erweiterung (`v3.0.0`) zur Synchronisation von Multi-Account-Cookies, XSRF-Tokens und erkannten Gemini-Modellstufen direkt an `127.0.0.1:8768`. |

## Architektur

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/architecture-light.svg">
    <img src="assets/readme/architecture-light.svg" alt="Gemini Omni 7-Crate-Workspace-Architektur" width="100%">
  </picture>
</p>

Der Workspace umfasst 7 Crates: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills` und `omni-tools`.

## CLI-Befehle

| Befehl | Kurzbeschreibung |
| :--- | :--- |
| `serve` | Startet Gateway (`:8081`), MCP (`:8767`) und Admin (`:8768`) in einem Daemon |
| `doctor` | Prüft Laufzeitbereitschaft, SQLite FTS5 und lokale AGY-Skill-Pfade (`--json`, `--live-probe`) |
| `status` | Gibt Bereitschaft und Version des Daemons aus (`--json`) |
| `skills` | Synchronisiert und durchsucht indizierte AGY / Open Agent Skills in SQLite FTS5 |
| `plugins` | Erkennt, aktiviert, deaktiviert und synchronisiert externe Plugins (REA, rust-anything, AGY, Claude) |
| `models` | Prüft oder synchronisiert kontospezifische Gemini-Web-Modelle nach `omni.db` |
| `tunnel` | Prüft oder stoppt den Tailscale- oder Cloudflare-MCP-Tunnel |
| `mcp-token` | Erstellt ein kurzlebiges zustandsloses HMAC-TTL-Token (`omni1.*`, `full` oder `readonly`, optional `--ip`) |
| `cdp-login` | Öffnet ein isoliertes Chromium-Anmeldefenster über CDP (`--account <id>`) |
| `connect` | Erstellt, schreibt oder entfernt Client-Konfigurationen (`claude`, `opencode`, `codex`, `cursor` oder `all`) |
| `launch` | Startet `claude` oder `agy` in einer isolierten Gemini-Omni-Umgebung ohne globale Änderungen (`--dry-run` möglich) |
| `relay` | Installiert Tier-basierte Subagent-Relay-Dateien für `antigravity` oder `claude` |

## API-Gateway-Nutzung (`:8081`)

Ab `v0.6.1` arbeitet `:8081` standardmäßig **fail-closed**: Ist `gateway.api_keys` leer, bleibt `gateway.allow_unauthenticated_localhost` auf `false`, sodass Clients das Token aus `secret-token.txt` übergeben müssen (oder `gateway.allow_unauthenticated_localhost = true` explizit in `config.json` setzen).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Hallo"}]}'
```

<details>
<summary>Beispiele für OpenAI Python SDK &amp; Google Gemini CLI</summary>

```python
from pathlib import Path
from openai import OpenAI

api_key = Path("secret-token.txt").read_text().strip()
client = OpenAI(base_url="http://127.0.0.1:8081/v1", api_key=api_key)
resp = client.chat.completions.create(
    model="gemini-4-neon@think=medium",
    messages=[{"role": "user", "content": "Fasse den aktuellen Workspace zusammen."}],
)
print(resp.choices[0].message.content)
```

Für Gemini-kompatible Clients wird die Basis-URL auf `http://127.0.0.1:8081` gesetzt und `/v1beta/models/{model}:generateContent` mit `x-goog-api-key` aufgerufen.

</details>

## Multi-Account & Cookie-Sync (`extension/`)

1. Öffne `chrome://extensions` (oder `brave://extensions`) und aktiviere **Developer mode**.
2. Klicke auf **Load unpacked** und wähle den Ordner `extension/`.
3. Melde dich bei `https://gemini.google.com/app` an, öffne das Popup **Gemini Omni Sync**, füge das Token aus `admin-token.txt` ein und klicke auf **Sync to Gemini Omni**.

## Sicherheit & Wartung

- **MCP-Zugriffskontrolle:** Bereichsgebundene HMAC-SHA256-TTL-Tokens (`omni1.*`, `readonly` oder `full`, optionale IP-Bindung), Auswertung des ganz rechten gültigen `X-Forwarded-For`-Hops nur bei direktem Loopback-Peer (`127.0.0.1` oder `::1`), strikte `Origin`-CORS-Prüfung und `Fail2BanStore`.
- **Fail-Closed-Auth und atomare Rotation:** Admin-TOTP verweigert die Anmeldung mit HTTP `503`, wenn es aktiviert ist und `admin-totp.txt` fehlt oder leer ist. Die Notfallrotation schreibt Tokens atomar neu und aktualisiert `SecretScrubber`.
- **Pfad- und Tool-Kontrollen:** Geschützte Systemordner und Geheimdateien (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`) sind blockiert. Destruktive Tools verlangen eine Freigabe und legen Undo-Snapshots an; `SecretScrubber` schwärzt Tokens in Protokollen und Tool-Ausgaben.
- **SQLite-Wartung:** `omni.db` läuft im WAL-Modus mit `PRAGMA auto_vacuum = INCREMENTAL`. Komprimierung und vollständige Freelist-Rückgabe lassen sich gezielt auslösen:

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

<details>
<summary>Marken-Assets &amp; Visuelle Identität (<code>assets/brand/</code>)</summary>

Alle Symbole und Banner folgen dem Designsystem des Repositories ([`design.md`](design.md) und [`assets/brand/DESIGN_PHILOSOPHY.md`](assets/brand/DESIGN_PHILOSOPHY.md)): Obsidian (`#13161D`), Warm Paper (`#F4F5F7`), Terracotta (`#C2410C` / `#EA580C`), Teal (`#0F766E` / `#14B8A6`) und Amber (`#B45309` / `#F59E0B`).

| Asset | Quelle &amp; Export | Synchronisierte Ziele |
| :--- | :--- | :--- |
| **Hauptlogo** | [`assets/brand/logo.svg`](assets/brand/logo.svg), [`logo.png`](assets/brand/logo.png) | `web/logo.png` (128px), `web/favicon.png` (32px) |
| **MCP-Server-Logo** | [`assets/brand/mcp-logo.svg`](assets/brand/mcp-logo.svg), [`mcp-logo.png`](assets/brand/mcp-logo.png) | `web/mcp-logo.png` (ausgeliefert durch `mcp.rs` unter `/logo.png`) |
| **Erweiterungslogo** | [`assets/brand/extension-logo.svg`](assets/brand/extension-logo.svg), [`extension-logo.png`](assets/brand/extension-logo.png) | `extension/icons/icon{16,32,48,128}.png` |
| **Repository-Banner** | [`assets/brand/banner.png`](assets/brand/banner.png) (1600x480) | GitHub Social Preview und Release-Hinweise |

<p align="center">
  <img src="assets/brand/banner.png" alt="Redaktionelles Repository-Banner von Gemini Omni" width="100%">
</p>

</details>

## Lizenz

Lizenziert unter der [MIT License](LICENSE).
