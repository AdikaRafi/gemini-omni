<p align="center">
  <img src="assets/readme/hero.svg" alt="Gemini Omni: Einheitlicher Rust-Daemon für LLM-Gateway, gehärteten PC-MCP-Server und Admin-SPA" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="CI-Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="MIT-Lizenz"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange?style=flat-square" alt="Rust Edition 2024">
  <img src="https://img.shields.io/badge/version-0.6.1-brightgreen?style=flat-square" alt="Version 0.6.1">
  <img src="https://img.shields.io/badge/platform-windows--first-0078D4?style=flat-square" alt="Windows-first">
</p>

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.id.md">Bahasa Indonesia</a> |
  <strong>Deutsch</strong> |
  <a href="README.fr.md">Français</a> |
  <a href="README.es.md">Español</a>
</p>

**Gemini Omni** ist ein einzelner, speichersparender Rust-Daemon (`~17 MB` Idle-RSS), der ein Multi-Account-Gemini-Web2API-Gateway (`:8081`), einen gehärteten PC-MCP-Server (`:8767`) mit Tailscale-/Cloudflare-Tunneling, eine Offline-first-Admin-SPA (`:8768`) und SQLite-FTS5-`SKILL.md`-Suche vereint.

> **Plattform- & Nutzungshinweis:** Gemini Omni ist **Windows-first** (`win32job`, `uiautomation`, PowerShell-Lifecycle-Skripte). Das Web2API-Gateway nutzt Browser-Sitzungscookies; die Nutzung erfolgt eigenverantwortlich im Hinblick auf die Nutzungsbedingungen des Anbieters.

## Dashboard-Vorschau

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Lokales Gemini-Omni-Admin-SPA-Dashboard (bereinigte Demodaten)" width="100%">
</p>

<sub>Offline mit bereinigten Demo-Telemetriedaten im Dunkelmodus gerendert — Multi-Account-Pool-Karten, 24-Stunden-Traffic-Diagramm, Live-KPIs für RAM/CPU/Skills und Tunnelstatus.</sub>

## Highlights

- **68 integrierte lokale PC-Tools** in 14 Kategorien (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` und `Skills`).
- **Multi-Account-Pooling & Failover** mit Tier-Labels, Prioritäts-Routing, 429/401-Cooldown-Erholung, weichen Stunden-/Tageslimits und 1-Klick-Browser-Cookie-Synchronisation.
- **Externer MCP-Plugin-Hub** mit progressiver `SKILL.md`-Erkennung über SQLite FTS5 (`porter unicode61` + `trigram`).
- **Fail-Closed-Sicherheit standardmäßig** ab `v0.6.1`: bereichsbeschränkte HMAC-TTL-Tokens (`omni1.*`), rechteste `X-Forwarded-For`-Auswertung, geschützte OS-/Geheimnispfade, Freigabewarteschlange, Undo-Snapshots und Live-`SecretScrubber`-Redaktion.

## Schnellstart

Erfordert die Rust-Toolchain (`cargo`) unter Windows.

```powershell
# 1. Release-Binary kompilieren
cargo build --release

# 2. Daemon im Hintergrund starten (nur lokal)
.\scripts\start.ps1

# Oder MCP öffentlich über Tailscale Funnel (:8443) bereitstellen
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Status, RAM-Verbrauch und Diagnose prüfen
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json
```

Öffnen Sie `http://127.0.0.1:8768/` und melden Sie sich mit dem Token aus `admin-token.txt` an (wird beim ersten Start automatisch erzeugt).

## Dienste & Ports

| Dienst | Adresse | Zweck |
| :--- | :--- | :--- |
| **LLM-Gateway** | `http://127.0.0.1:8081` | OpenAI- (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic- (`/v1/messages`) und Google-kompatible (`/v1beta/models`) Endpunkte mit Multi-Account-Pooling, 429/401-Failover und bis zu 6 Bildanhängen pro Anfrage. |
| **PC-MCP-Server** | `http://127.0.0.1:8767` | Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`) und minimales `/health` für lokale PC-Tools sowie externe MCP-Plugins. |
| **Admin-SPA & Agent** | `http://127.0.0.1:8768` | Lokales Dashboard für Account-Routing, Nutzungslimits, Plugins, Skills, Zugriffsrahmen, Freigaben, Undo-Snapshots und lokalen Agenten-Chat. |

## Architektur

<p align="center">
  <img src="assets/readme/architecture.svg" alt="Gemini Omni 7-Crate-Workspace-Architektur" width="100%">
</p>

Der Workspace umfasst 7 Crates: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills` und `omni-tools`.

## CLI-Befehle

| Befehl | Beschreibung |
| :--- | :--- |
| `serve` | Startet den einheitlichen Daemon für Gateway (`:8081`), MCP (`:8767`) und Admin (`:8768`) |
| `doctor` / `status` | Prüft Laufzeitbereitschaft, SQLite FTS5, lokale Skill-Verzeichnisse und Daemon-Version |
| `skills` / `plugins` | Durchsucht indizierte Agent-Skills und verwaltet externe MCP-Plugins |
| `models` | Prüft oder synchronisiert dynamische Gemini-Web-Modelle pro Konto |
| `tunnel` | Prüft oder stoppt den Tailscale-/Cloudflare-MCP-Tunnel |
| `mcp-token` | Erstellt ein kurzlebiges, zustandsloses HMAC-TTL-Token (`omni1.*`) für den MCP-Zugriff |
| `cdp-login` | Öffnet ein einmaliges Chromium-Anmeldefenster zum Speichern von Cookies via CDP |
| `connect` | Erzeugt, schreibt oder entfernt Client-Konfigurationen (`claude`, `opencode`, `codex`, `cursor`) |
| `launch` / `relay` | Startet isolierte Claude-Code-/Antigravity-Sitzungen oder installiert Tier-bewusste Relay-Agenten |

## API-Gateway-Nutzung (`:8081`)

Ab `v0.6.1` arbeitet `:8081` **standardmäßig fail-closed**: Wenn `gateway.api_keys` leer ist, müssen Clients das Token aus `secret-token.txt` senden (oder `gateway.allow_unauthenticated_localhost = true` explizit in `config.json` setzen).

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

Für Gemini-kompatible Clients setzen Sie die Basis-URL auf `http://127.0.0.1:8081` und rufen `/v1beta/models/{model}:generateContent` mit `x-goog-api-key` auf.

</details>

## Multi-Account & Cookie-Sync (`extension/`)

1. Öffnen Sie `chrome://extensions` (oder `brave://extensions`) und aktivieren Sie den **Entwicklermodus**.
2. Klicken Sie auf **Entpackte Erweiterung laden** und wählen Sie den Ordner `extension/`.
3. Melden Sie sich bei `https://gemini.google.com/app` an, öffnen Sie **Gemini Omni Cookie Sync**, fügen Sie `admin-token.txt` ein und klicken Sie auf **1-Click Push to Gemini Omni**.

## Sicherheit & Wartung

- **Zero-Trust-MCP:** Bereichsbeschränkte HMAC-SHA256-TTL-Tokens (`omni1.*`, `readonly` oder `full`, optionale IP-Bindung), rechteste `X-Forwarded-For`-Auswertung bei Loopback-Proxys, striktes Host/Origin-CORS und `Fail2BanStore`.
- **Fail-Closed-Auth & atomare Rotation:** Admin-TOTP verweigert die Anmeldung (`503`), falls ein Secret fehlt oder leer ist; die Notfallrotation schreibt Tokens atomar neu und aktualisiert `SecretScrubber` im laufenden Betrieb.
- **Ausführungsschutz:** Geschützte OS-Verzeichnisse und Geheimdateien sind gesperrt; destruktive Tools erfordern Freigabe und erstellen Undo-Snapshots; `SecretScrubber` schwärzt Tokens in Protokollen und Tool-Ausgaben.
- **Speicherpflege:** SQLite läuft im WAL-Modus mit `PRAGMA auto_vacuum = INCREMENTAL`. Komprimierung und vollständige Freelist-Rückgewinnung bei Bedarf auslösen:

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

## Lizenz

Lizenziert unter der [MIT-Lizenz](LICENSE).
