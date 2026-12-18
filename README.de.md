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

**Gemini Omni** kompiliert zu einem einzigen Rust-Daemon für ein Multi-Account-Gemini-Web2API-Gateway (`:8081`), einen lokalen PC-MCP-Server (`:8767`) mit optionalem Tailscale- oder Cloudflare-Tunnel, eine über `rust-embed` eingebettete Admin-SPA (`:8768`) und SQLite-FTS5-Suche für `SKILL.md`.

> **Plattform- & Nutzungsbedingungen-Hinweis:** Gemini Omni wird **Windows-first** entwickelt (`win32job`, Windows UI Automation, PowerShell-Skripte und Windows-CI) und lässt sich auch auf **macOS** und **Linux** (Desktop oder Headless-Server) aus dem Quellcode kompilieren. Das Web2API-Gateway nutzt Browser-Sitzungscookies; Verwendung auf eigene Verantwortung gemäß den Nutzungsbedingungen des Anbieters.

## Inhaltsverzeichnis

- [Dashboard-Vorschau](#dashboard-vorschau)
- [Funktionen](#funktionen)
- [Betriebssystem-Kompatibilitätsmatrix](#betriebssystem-kompatibilitätsmatrix)
- [Installationsanleitung (Von 0 bis Advanced)](#installationsanleitung-von-0-bis-advanced)
  - [Stufe 1: Einsteiger (Von Null)](#stufe-1-einsteiger-von-null)
  - [Stufe 2: Fortgeschrittene (KI-Clients, Multi-Account, Tunnel, Autostart)](#stufe-2-fortgeschrittene-ki-clients-multi-account-tunnel-autostart)
  - [Stufe 3: Experten (Feature-Flags, Zero-Trust-MCP, Env-Variablen, Betrieb)](#stufe-3-experten-feature-flags-zero-trust-mcp-env-variablen-betrieb)
  - [Fehlerbehebung bei der Installation](#fehlerbehebung-bei-der-installation)
- [Dienste und Ports](#dienste-und-ports)
- [Architektur](#architektur)
- [CLI-Befehle](#cli-befehle)
- [API-Gateway-Nutzung](#api-gateway-nutzung)
- [Sicherheit und Wartung](#sicherheit-und-wartung)
- [Lizenz](#lizenz)

## Dashboard-Vorschau

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Lokales Admin-SPA-Dashboard von Gemini Omni (bereinigte Demodaten)" width="100%">
</p>

<sub>Statischer Screenshot mit bereinigten Demodaten im Dunkelmodus: Multi-Account-Pool-Karten, 24h-Verkehrsdiagramm, RAM/CPU/Skills-KPIs und Tunnel-Status.</sub>

## Funktionen

- **68 integrierte lokale PC-Tools** in 14 Kategorien (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` und `Skills`).
- **Multi-Account-Pool und Failover** mit Tier-Labels, Prioritäts-Routing, 429/401-Cooldown-Wiederherstellung, stündlichen/täglichen Soft-Limits und Cookie-Synchronisation per Browser-Erweiterung.
- **Externer MCP-Plugin-Hub** mit progressiver `SKILL.md`-Erkennung auf Basis von SQLite FTS5 (`porter unicode61` und `trigram`).
- **Fail-Closed-Standard ab `v0.6.1`:** bereichsgebundene HMAC-TTL-Tokens (`omni1.*`), Parsing des äußersten rechten `X-Forwarded-For` auf Loopback-Proxys, gesperrte OS-/Geheimnispfade, Freigabe-Warteschlange, Undo-Snapshots und `SecretScrubber`-Schwärzung.

## Betriebssystem-Kompatibilitätsmatrix

Übersicht basierend auf dem tatsächlichen Quellcode (`Cargo.toml`, `crates/*` und `.github/workflows/ci.yml`):

| Betriebssystem | Support-Stufe | Enthaltene Funktionen | Plattform-Hinweise & Einschränkungen |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Tier 1 (Primär & CI)** | Vollständiger Daemon, alle 68 Tools, `win32job`-Prozessisolation, UI Automation (`inspect_ui`, `click_element`), System-Tray, `cdp-login`, PowerShell-Skripte (`start.ps1`, `install-autostart.ps1`, `swap-restart.ps1`, `cutover-to-prod.ps1`) | Automatisch in GitHub Actions (`windows-latest`) getestet. Benötigt Microsoft C++ Build Tools für den MSVC-Linker. |
| **macOS (Apple Silicon / Intel)** | **Tier 2 (Aus Quellcode)** | Kern-Daemon (`serve`), LLM-Gateway (`:8081`), MCP (`:8767`), Admin-SPA (`:8768`), gebündeltes SQLite FTS5, `connect`, `launch`, `relay`, `mcp-token`, Tailscale/Cloudflare-Tunnel, `cdp-login` (erkennt Chrome/Brave/Chromium/Edge in `/Applications`) | `inspect_ui`/`click_element` (UIA) und `win32job` sind Windows-exklusiv. PowerShell-Skripte entfallen (Binary direkt oder über `launchd` starten). Bildschirm-/Eingabe-Tools (`xcap`/`enigo`) benötigen Bildschirmaufnahme- und Bedienungshilfen-Rechte. |
| **Linux Desktop (X11 / Wayland)** | **Tier 2 (Aus Quellcode)** | Kern-Daemon, LLM-Gateway, MCP, Admin-SPA, gebündeltes SQLite FTS5, `cdp-login` (erkennt `/usr/bin/google-chrome`, `brave-browser`, `chromium`), `open_application` (`xdg-open`), `/proc/self/statm`-RSS-Messung | `inspect_ui`/`click_element` (UIA) und `win32job` sind Windows-exklusiv. Das Standard-Feature `tray` benötigt GTK3- und AppIndicator-Entwicklungspakete. |
| **Linux Headless / VPS** | **Tier 2 (Minimal-Build)** | LLM-Gateway (`:8081`), MCP (`:8767`), Admin-SPA (`:8768`), gebündeltes SQLite FTS5, `mcp-token`, Tailscale/Cloudflare-Tunnel, optional `telegram` | Mit `--no-default-features` bauen, um `tray-icon` und GUI-Bibliotheken wegzulassen. Cookies per SSH-Portweiterleitung zu `127.0.0.1:8768` synchronisieren. |

---

## Installationsanleitung (Von 0 bis Advanced)

### Stufe 1: Einsteiger (Von Null)

Gemini Omni nutzt **Rust Edition 2024** und benötigt **Rust 1.85 oder neuer** (`rustc --version`).

#### Schritt 0: Voraussetzungen installieren

<details open>
<summary><strong>Windows 10 / 11 (Empfohlen)</strong></summary>

1. **PowerShell** öffnen und Git sowie Rustup installieren:
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
2. **Microsoft C++ Build Tools** (Workload **Desktopentwicklung mit C++**) installieren:
   ```powershell
   winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
3. PowerShell neu öffnen und prüfen (`rustc` mindestens `1.85.0`):
   ```powershell
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>macOS (Apple Silicon &amp; Intel)</strong></summary>

```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
git --version && rustc --version && cargo --version
```

</details>

<details>
<summary><strong>Linux Desktop &amp; Headless VPS</strong></summary>

```bash
# Ubuntu / Debian (Desktop mit Tray/GUI)
sudo apt update && sudo apt install -y git build-essential pkg-config libgtk-3-dev libayatana-appindicator3-dev libxdo-dev

# Ubuntu / Debian (Headless VPS)
sudo apt update && sudo apt install -y git build-essential

# Fedora (Desktop)
sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel

# Arch Linux (Desktop)
sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool

# Rust installieren
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

</details>

#### Schritt 1: Klonen und kompilieren

```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni

# Standard-Build (Windows / macOS / Linux Desktop)
cargo build --release

# Oder Minimal-Build für Headless-Linux / VPS
cargo build --release --no-default-features
```

Die fertige ausführbare Datei liegt unter `target\release\gemini-omni.exe` (Windows) bzw. `./target/release/gemini-omni` (macOS/Linux).

#### Schritt 2: Daemon starten

```powershell
# Windows (Hintergrund-Daemon)
.\scripts\start.ps1
.\scripts\start.ps1 -Status
.\scripts\start.ps1 -Stop
```

```bash
# macOS / Linux (Vordergrund)
./target/release/gemini-omni serve
```

Beim ersten Start entstehen im Datenverzeichnis: `config.json`, `omni.db`, `admin-token.txt` (Dashboard- und Erweiterungs-Login) sowie `secret-token.txt` (Gateway- und MCP-Token). Beide Token-Dateien vertraulich behandeln.

#### Schritt 3: Google-Gemini-Konto verbinden

- **Option A (Browser-Erweiterung `extension/`):** `chrome://extensions` (oder `brave://extensions` / `edge://extensions`) öffnen, **Entwicklermodus** aktivieren, **Entpackte Erweiterung laden** klicken und `extension/` wählen. Bei `https://gemini.google.com/app` anmelden, das Popup **Gemini Omni Cookie Sync** öffnen, den Inhalt von `admin-token.txt` einfügen und auf **Sync to Gemini Omni** klicken.
- **Option B (CLI-CDP-Login):** `./target/release/gemini-omni cdp-login --account main --label "Primary"` ausführen und im geöffneten Chromium-Fenster anmelden.

#### Schritt 4: Dashboard öffnen und prüfen

`http://127.0.0.1:8768/` öffnen, mit dem Token aus `admin-token.txt` anmelden und den Zustand prüfen:

```bash
./target/release/gemini-omni status --json
./target/release/gemini-omni doctor --json
./target/release/gemini-omni models sync
```

---

### Stufe 2: Fortgeschrittene (KI-Clients, Multi-Account, Tunnel, Autostart)

- **KI-Clients automatisch verbinden (`connect`):**
  ```bash
  ./target/release/gemini-omni connect all              # Vorschau (Tokens geschwärzt)
  ./target/release/gemini-omni connect claude --write   # claude | opencode | codex | cursor | all
  ./target/release/gemini-omni connect claude --remove  # Sauber entfernen
  ```
- **Isolierter Start & Subagent-Relays (`launch`, `relay`):**
  ```bash
  ./target/release/gemini-omni launch claude --dry-run
  ./target/release/gemini-omni launch claude
  ./target/release/gemini-omni relay install --target antigravity
  ```
- **Multi-Account-Pool:** Weitere Konten via **Sync All Tabs** oder `cdp-login --account backup1` hinzufügen und `gateway.routing_strategy` (`priority_failover`, `round_robin`, `pinned`) in der Admin-SPA wählen.
- **Fernzugriff via Tunnel:**
  ```bash
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
  ./target/release/gemini-omni serve --tunnel cloudflare
  ./target/release/gemini-omni tunnel status --json
  ```
- **Autostart je Betriebssystem:**
  - **Windows:** `.\scripts\install-autostart.ps1 -Enable` (deaktivieren mit `-Disable`).
  - **macOS:** `~/Library/LaunchAgents/com.gemini-omni.plist` mit `gemini-omni serve --data-dir <pfad>` anlegen und über `launchctl load -w` laden.
  - **Linux:** `~/.config/systemd/user/gemini-omni.service` anlegen und über `systemctl --user enable --now gemini-omni` aktivieren (auf VPS zusätzlich `loginctl enable-linger "$USER"`).

---

### Stufe 3: Experten (Feature-Flags, Zero-Trust-MCP, Env-Variablen, Betrieb)

- **Cargo-Feature-Flags:** Standardmäßig aktiv sind `cdp-browser`, `tray`, `telegram`. Für minimale Server `--no-default-features` nutzen (optional kombiniert mit `--features telegram` oder `--features cdp-browser`).
- **Zero-Trust-HMAC-TTL-Tokens (`mcp-token`):**
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ./target/release/gemini-omni mcp-token --ttl 2h --scope full --ip 203.0.113.10 --json
  ```
- **Skills & Externe MCP-Plugins:** `skills sync`, `skills search "<begriff>"`, `plugins list`, `plugins enable <id>`, `plugins sync`.
- **Umgebungsvariablen:** `OMNI_CDP_BROWSER_BIN` (Browser-Pfad), `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS` (SQLite-Wartungsintervall), `GEMINI_OMNI_TELEGRAM_TOKEN`, `GEMINI_OMNI_TELEGRAM_CHATS`, `GEMINI_OMNI_LOOPBACK_UPSTREAM`.
- **Upgrades & SQLite-Wartung:** Unter Windows stehen `scripts/swap-restart.ps1` und `scripts/cutover-to-prod.ps1` bereit. Manuelle WAL-Kompaktierung:
  ```bash
  curl -X POST "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" \
    -H "x-admin-token: $(cat admin-token.txt)"
  ```

### Fehlerbehebung bei der Installation

<details>
<summary><strong>Häufige Installationsprobleme nach OS</strong></summary>

| Problem | OS | Lösung |
| :--- | :--- | :--- |
| `feature edition2024 is required` | Alle | Rust ist älter als 1.85. `rustup update stable` ausführen. |
| `linker 'link.exe' not found` | Windows | Visual Studio Build Tools mit **Desktopentwicklung mit C++** installieren. |
| `running scripts is disabled` | Windows | `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1` verwenden. |
| `HTTP 401 Unauthorized` auf `:8081` | Alle | Ab `v0.6.1` ist `:8081` fail-closed. `Authorization: Bearer <secret-token.txt>` senden. |
| Screenshot-/Maus-Tools scheitern | macOS | Rechte für **Bildschirmaufnahme** und **Bedienungshilfen** erteilen. |
| Build-Fehler bei `gtk-sys` / `libappindicator` | Linux | `libgtk-3-dev libayatana-appindicator3-dev` installieren oder `--no-default-features` bauen. |
| Cookies auf Headless-VPS synchronisieren | Linux | Port weiterleiten (`ssh -L 8768:127.0.0.1:8768 user@vps`) und lokal mit der Erweiterung und dem VPS-`admin-token.txt` synchronisieren. |

</details>

---

## Dienste und Ports

| Symbol | Dienst | Adresse | Zweck |
| :---: | :--- | :--- | :--- |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Gemini Omni Hauptlogo"> | **LLM-Gateway** | `http://127.0.0.1:8081` | OpenAI- (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic- (`/v1/messages`, `/v1/messages/count_tokens`), Google- (`/v1beta/models`) und `/v1/agent/run`-Endpunkte mit Multi-Account-Pooling, 429/401-Failover und bis zu 6 Bildanhängen pro Anfrage. |
| <img src="assets/brand/mcp-logo.svg" width="28" height="28" alt="Gemini Omni MCP-Server-Logo"> | **PC-MCP-Server** | `http://127.0.0.1:8767` | Streamable HTTP (`/mcp`, `/{token}/mcp`), SSE (`/sse`, `/{token}/sse`), Icon-Metadaten (`/logo.png`) und minimaler unauthentifizierter `/health`-Endpunkt für lokale PC-Tools und externe MCP-Plugins. |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Gemini Omni Admin-SPA-Logo"> | **Admin-SPA & Agent** | `http://127.0.0.1:8768` | Lokales Dashboard (Assets per `rust-embed` eingebettet) für Routing, Nutzungslimits, Plugins, Skills, Zugriffsrahmen, Freigaben, Undo-Snapshots und lokalen Agenten-Chat. |
| <img src="assets/brand/extension-logo.svg" width="28" height="28" alt="Gemini Omni Cookie-Sync-Erweiterungslogo"> | **Cookie-Sync-Erweiterung** | `extension/` (MV3) | Chromium-Erweiterung (`v3.0.0`), die Multi-Account-Google-Cookies, XSRF-Tokens und erkannte Gemini-Modell-Tiers direkt an `127.0.0.1:8768` synchronisiert. |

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

| Befehl | Beschreibung |
| :--- | :--- |
| `serve` | Startet Gateway (`:8081`), MCP (`:8767`) und Admin (`:8768`) in einem Daemon |
| `doctor` | Prüft Laufzeitbereitschaft, SQLite FTS5 und lokale AGY-Skill-Wurzeln (`--json`, `--live-probe`) |
| `status` | Gibt Daemon-Bereitschaft und Version aus (`--json`) |
| `skills` | Synchronisiert und durchsucht indizierte AGY / Open Agent Skills in SQLite FTS5 (`sync`, `search`) |
| `plugins` | Erkennt, aktiviert, deaktiviert und synchronisiert externe Plugins (REA, `rust-anything`, AGY, Claude) |
| `models` | Prüft oder synchronisiert kontospezifische Gemini-Web-Modelle in `omni.db` (`sync`, `list`) |
| `tunnel` | Prüft oder stoppt den Tailscale- oder Cloudflare-MCP-Tunnel (`status`, `stop`) |
| `mcp-token` | Erstellt ein kurzlebiges zustandsloses HMAC-TTL-Token (`omni1.*`, `full` oder `readonly`, optional `--ip`) |
| `cdp-login` | Öffnet ein isoliertes Chromium-Anmeldefenster über CDP (`--account <id>`) |
| `connect` | Erzeugt, schreibt oder entfernt Client-Konfigurationen (`claude`, `opencode`, `codex`, `cursor` oder `all`) |
| `launch` | Startet `claude` oder `agy` in einer isolierten Gemini-Omni-Umgebung (`--dry-run` unterstützt) |
| `relay` | Installiert tier-bewusste Subagent-Relay-Dateien für `antigravity` oder `claude` |

## API-Gateway-Nutzung

Seit `v0.6.1` arbeitet `:8081` standardmäßig **fail-closed**: ist `gateway.api_keys` leer, bleibt `gateway.allow_unauthenticated_localhost` auf `false`, sodass Clients das Token aus `secret-token.txt` senden müssen (oder `gateway.allow_unauthenticated_localhost = true` explizit in `config.json` setzen).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Hallo"}]}'
```

<details>
<summary>OpenAI Python SDK &amp; Google Gemini API Beispiele</summary>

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

Für Gemini-Clients die Basis-URL auf `http://127.0.0.1:8081` setzen und `/v1beta/models/{model}:generateContent` mit `x-goog-api-key` aufrufen.

</details>

## Sicherheit und Wartung

- **MCP-Zugriffskontrolle:** Bereichsgebundene HMAC-SHA256-TTL-Tokens (`omni1.*`, `readonly` oder `full`, optionale IP-Bindung), Parsing des äußersten rechten gültigen `X-Forwarded-For` nur bei Loopback-TCP-Peer (`127.0.0.1` oder `::1`), striktes `Origin`-CORS und `Fail2BanStore`.
- **Fail-Closed-Authentifizierung und atomare Rotation:** Admin-TOTP lehnt Anmeldungen mit HTTP `503` ab, wenn es aktiviert ist und `admin-totp.txt` fehlt oder leer ist. Die Notfall-Rotation schreibt Tokens atomar neu und aktualisiert `SecretScrubber`.
- **Pfad- und Tool-Kontrollen:** Geschützte Betriebssystemverzeichnisse und Geheimnisdateien (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`, `config.json`, `omni.db`) sind gesperrt. Destruktive Tools erfordern eine Freigabe und erstellen Undo-Snapshots, während `SecretScrubber` Tokens aus Logs und Tool-Ausgaben entfernt.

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

Lizenziert unter der [MIT-Lizenz](LICENSE).
