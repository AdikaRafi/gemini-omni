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
  <a href="https://github.com/AdikaRafi/gemini-omni/releases/latest"><img src="https://img.shields.io/github/v/release/AdikaRafi/gemini-omni?style=flat-square&color=0F766E&label=release" alt="Neueste Version"></a>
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

| Abschnitt | Schwerpunkt | Ideal für |
| :--- | :--- | :--- |
| [Dashboard-Vorschau](#dashboard-vorschau) | Lokales Control-Plane-Dashboard (ohne lokalen Chat) | Erster Überblick |
| [Funktionen](#funktionen) | 68 PC-Tools, Multi-Account, Funnel, System Tray, FTS5-Skills | Funktionsübersicht |
| [Betriebssystem-Kompatibilitätsmatrix](#betriebssystem-kompatibilitätsmatrix) | Windows (Tier 1), macOS, Linux Desktop & Headless-VPS | Plattform-Check |
| [Installationsanleitung (Von Null)](#installationsanleitung-von-null) | KI-Agent-Prompt, 1-Zeilen-Prebuilt-Installer, manuelle Schritte | Schneller Einstieg |
| [Mit Gemini verbinden (Add MCP Server)](#mit-gemini-verbinden-add-mcp-server) | Tailscale-Funnel-URL direkt in Gemini als MCP-Server eintragen | Gemini-Nutzer |
| [Eigene Skills & Plugins manuell hinzufügen](#eigene-skills--plugins-manuell-hinzufügen) | `SKILL.md` anlegen, `mcp_servers.json` oder `plugin.json` konfigurieren | Erweiterung |
| [MCP-Einrichtung in Gemini Omni](#mcp-einrichtung-in-gemini-omni) | Endpunkte, Exposure-Modi und KI-Clients (Claude, Codex, OpenCode, Cursor) | Client-Setup |
| [Remote-Tunnel-Einrichtung (Tailscale & Cloudflare)](#remote-tunnel-einrichtung-tailscale--cloudflare) | Always-on Tailscale Funnel (`https://*.ts.net`) & Cloudflare | HTTPS-Fernzugriff |
| [Optionale Extras](#optionale-extras) | Multi-Account, Windows-Autostart, System-Tray-Exit & Expertenoptionen | Feintuning |
| [Fehlerbehebung](#fehlerbehebung) | Lösungen für Tailscale, Funnel, SmartScreen und Ports | Problemlösung |
| [Dienste und Ports](#dienste-und-ports) | Portübersicht (`:8081`, `:8767`, `:8768`) | Referenz |
| [Architektur](#architektur) | 7-Crate-Rust-Workspace-Diagramm | Entwickler |
| [CLI-Befehle](#cli-befehle) | Alle `gemini-omni`-Unterbefehle (`autostart`, `connect`, usw.) | Automatisierung |
| [API-Gateway-Nutzung](#api-gateway-nutzung) | OpenAI- / Anthropic- / Gemini-API-Beispiele | Integration |
| [Sicherheit und Wartung](#sicherheit-und-wartung) | Fail-Closed-Standards, TTL-Tokens und SQLite-Wartung | Sicherheitsprüfung |
| [Lizenz](#lizenz) | MIT-Lizenz | Rechtliches |

## Dashboard-Vorschau

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/dashboard.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/dashboard-light.png">
    <img src="assets/readme/dashboard.png" alt="Lokales Admin-SPA-Dashboard von Gemini Omni im adaptiven Dunkel- und Hellmodus (bereinigte Demodaten)" width="100%">
  </picture>
</p>

<sub>Adaptive Dunkel-/Hellmodus-Vorschau mit bereinigten Demodaten: Multi-Account-Pool-Karten, 24h-Verkehrsdiagramm, RAM/CPU/Skills-KPIs und Tunnel-Status.</sub>

<table>
  <tr>
    <td width="50%">
      <img src="assets/readme/connect-gemini.png" alt="Gemini Omni Ansicht KI-Clients verbinden mit Gemini Add MCP Server" width="100%">
      <br><sub><strong>KI-Clients verbinden</strong>: Fertige Konfigurationen für Gemini Add MCP Server, Claude Code, Cursor, OpenCode und Codex.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/skills-fts5.png" alt="Gemini Omni Skills-Verzeichnis mit SQLite-FTS5-Suche" width="100%">
      <br><sub><strong>Skills-Verzeichnis (FTS5)</strong>: Lokale <code>SKILL.md</code>-Indizierung mit schneller Volltext- und Trigramm-Suche.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="assets/readme/plugins-mcp.png" alt="Gemini Omni MCP-Plugins-Hub mit zwischengespeicherten Schemas und On-Demand-Stdio" width="100%">
      <br><sub><strong>MCP-Plugins-Hub</strong>: Zwischengespeicherte Tool-Schemas mit On-Demand-Stdio-Start und automatischem Idle-Reaper.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/usage-limits.png" alt="Gemini Omni Multi-Account-Nutzung und Kontingentlimits" width="100%">
      <br><sub><strong>Nutzung &amp; Limits</strong>: Multi-Account-Kontingente, Latenzaufschlüsselung und automatischer Failover-Status.</sub>
    </td>
  </tr>
</table>

## Funktionen

- **Schlanke native Rust-Laufzeit (`v0.6.4`):** Einzelne `lto = "fat"`-Binary (~7,1 MB; ~7,4 MB Gesamtpaket inkl. Admin-SPA, Erweiterung und Skripte) ohne Electron- oder WebView2-Overhead.
- **Lazy On-Demand MCP-Hub & Win32-Job-Object-Reaper:** Zwischenspeichert externe `tools/list`-Schemas in `mcp_tool_cache.json` (0 Node.js-/Python-Prozesse im Leerlauf), startet Stdio-Plugins erst bei Aufruf und beendet inaktive Prozessbäume nach 120s automatisch (`server.mcp_stdio_idle_timeout_secs`).
- **Selbstkomprimierendes SQLite & Speicherlimits:** 2-MB-WAL-Limit (`journal_size_limit`), automatische FTS5-Optimierung (`optimize`) + `VACUUM` und ein 8-MB-Gesamtlimit für `undo/`.
- **Always-on unter Windows:** Standardmäßig aktivierter Windows-Autostart inkl. Tailscale-Funnel-Boot-Retry (`https://*.ts.net`) und natives System-Tray-Symbol (Dashboard öffnen, MCP-URL kopieren, sauber beenden).
- **Fokussierte Control Plane (ohne lokalen Chat):** Verwaltung für **Skills (FTS5)**, **MCP-Plugins**, **Multi-Account-Failover** und **AI-Gateway-Connect** (`Gemini Add MCP Server`, Claude Code, OpenCode, Codex, Cursor).
- **68 integrierte lokale PC-Tools** in 14 Kategorien (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` und `Skills`).
- **Fail-Closed-Standard:** Bereichsgebundene HMAC-TTL-Tokens (`omni1.*`), Parsing des äußersten rechten `X-Forwarded-For`, gesperrte OS-/Geheimnispfade, Freigabe-Warteschlange, Undo-Snapshots und `SecretScrubber`.

### Gemessener Ressourcenbedarf (v0.6.4)

| Metrik | Messwert | Aufschlüsselung / Hinweise |
| :--- | :--- | :--- |
| **Daemon-RAM (Leerlauf)** | **9,28 MB WS** (`11,23 MB` privat) | Reduziert auf **1,57 MB WS** (`12,01 MB` privat; `12,05 MB` inkl. `conhost.exe`) nach Wartung; `0` inaktive Node.js-/Python-Prozesse |
| **Release-Paket (Dist)** | **7,41 MB** | `gemini-omni.exe` `7,09 MB` (`lto = "fat"`), `web/` `0,25 MB`, `extension/` `0,04 MB`, `scripts/` `0,03 MB` |
| **Laufzeitdaten (nach Vacuum)** | **3,04 MB** | `omni.db` `2,24 MB` (`274` FTS5-Skills), `mcp_tool_cache.json` `0,45 MB`, `undo/` `0,23 MB`, `logs/` `0,10 MB`, `omni.db-wal` `0 MB` |
| **Gesamter Speicherbedarf** | **10,45 MB** | Distribution + aktive Laufzeitdaten gemessen unter Windows 11 x64 |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/benchmark-ram.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/benchmark-ram-light.png">
    <img src="assets/readme/benchmark-ram.png" alt="RAM- und Speicherplatz-Benchmark von Gemini Omni v0.6.4 unter Windows 11 x64" width="100%">
  </picture>
</p>

<sub>Gemessener RAM- und Speicherbedarf von v0.6.4 unter Windows 11 x64: 9,28 MB Working Set im Leerlauf (1,57 MB nach Trim), 0 inaktive Node.js-/Python-Prozesse und 10,45 MB Gesamtspeicher.</sub>

## Betriebssystem-Kompatibilitätsmatrix

Übersicht basierend auf dem tatsächlichen Quellcode (`Cargo.toml`, `crates/*` und `.github/workflows/ci.yml`):

| Betriebssystem | Support-Stufe | Enthaltene Funktionen | Plattform-Hinweise & Einschränkungen |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Tier 1 (Primär & CI)** | Vollständiger Daemon, alle 68 Tools, `win32job`-Prozessisolation, UI Automation (`inspect_ui`, `click_element`), System-Tray, `cdp-login`, PowerShell-Skripte (`start.ps1`, `install-autostart.ps1`, `swap-restart.ps1`, `cutover-to-prod.ps1`) | Automatisch in GitHub Actions (`windows-latest`) getestet. Benötigt Microsoft C++ Build Tools für den MSVC-Linker. |
| **macOS (Apple Silicon / Intel)** | **Tier 2 (Aus Quellcode)** | Kern-Daemon (`serve`), LLM-Gateway (`:8081`), MCP (`:8767`), Admin-SPA (`:8768`), gebündeltes SQLite FTS5, `connect`, `launch`, `relay`, `mcp-token`, Tailscale/Cloudflare-Tunnel, `cdp-login` (erkennt Chrome/Brave/Chromium/Edge in `/Applications`) | `inspect_ui`/`click_element` (UIA) und `win32job` sind Windows-exklusiv. PowerShell-Skripte entfallen (Binary direkt oder über `launchd` starten). Bildschirm-/Eingabe-Tools (`xcap`/`enigo`) benötigen Bildschirmaufnahme- und Bedienungshilfen-Rechte. |
| **Linux Desktop (X11 / Wayland)** | **Tier 2 (Aus Quellcode)** | Kern-Daemon, LLM-Gateway, MCP, Admin-SPA, gebündeltes SQLite FTS5, `cdp-login` (erkennt `/usr/bin/google-chrome`, `brave-browser`, `chromium`), `open_application` (`xdg-open`), `/proc/self/statm`-RSS-Messung | `inspect_ui`/`click_element` (UIA) und `win32job` sind Windows-exklusiv. Das Standard-Feature `tray` benötigt GTK3- und AppIndicator-Entwicklungspakete. |
| **Linux Headless / VPS** | **Tier 2 (Minimal-Build)** | LLM-Gateway (`:8081`), MCP (`:8767`), Admin-SPA (`:8768`), gebündeltes SQLite FTS5, `mcp-token`, Tailscale/Cloudflare-Tunnel, optional `telegram` | Mit `--no-default-features` bauen, um `tray-icon` und GUI-Bibliotheken wegzulassen. Cookies per SSH-Portweiterleitung zu `127.0.0.1:8768` synchronisieren. |

---

## Installationsanleitung (Von Null)

Du brauchst **keine** Vorkenntnisse mit Rust oder Servern, um Gemini Omni zu installieren. Mit einem veröffentlichten **Prebuilt-Release** sind es nur **~10 MB** **ohne Rust oder C++-Compiler**. Die Kompilierung aus dem Quellcode (Fallback) dauert etwa **10 bis 15 Minuten** und benötigt unter Windows ca. **5 bis 12 GB**.

### Schnellster Weg: Von einem KI-Agenten installieren lassen

Wenn du bereits einen KI-Coding-Agenten nutzt (**Claude Code**, **Cursor**, **Antigravity**, **OpenCode** oder **Codex**), kopiere diesen Prompt einfach in den Chat. Der Agent prüft dein System, installiert fehlende Programme, baut Gemini Omni und sagt dir genau, wann du dich bei Google anmelden sollst.

```text
Bitte installiere und richte Gemini Omni (https://github.com/AdikaRafi/gemini-omni) auf meinem Computer ein.

Folge diesen Schritten und erkläre verständlich, was du tust:
1. Erkenne mein Betriebssystem (Windows, macOS, Linux Desktop oder Headless-Linux-VPS) und die CPU-Architektur.
2. **Prebuilt-Release zuerst prüfen (kein Rust oder C++ nötig, ~10 MB):**
   - Nutze die direkten Release-URLs unter https://github.com/AdikaRafi/gemini-omni/releases/latest (vermeidet `api.github.com`-Rate-Limits; SHA256 mit `SHA256SUMS.txt` prüfen).
   - Windows (x86_64): `irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex` (Standardpfad `%LOCALAPPDATA%\GeminiOmni`).
   - macOS / Linux (x86_64): `curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh` (Headless-VPS: `| GEMINI_OMNI_HEADLESS=1 sh`; Standardpfad `~/.local/share/gemini-omni`; macOS: bei Bedarf `xattr -d com.apple.quarantine`).
   - Wenn das klappt, überspringe Schritt 3.
3. **Fallback (aus dem Quellcode bauen NUR wenn kein passendes Release existiert, z. B. HTTP 404, oder ich es wünsche):**
   - Git, aktuelles Rust/Cargo stable (`tray-icon 0.28` benötigt Rust 1.92+ für Desktop-Defaults; edition2024 mind. 1.85+) und C/C++-Compiler prüfen/installieren (vor Admin-/sudo-Befehlen fragen).
   - Linux-Pakete: `pkg-config libclang-dev libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libgbm-dev libxdo-dev libgtk-3-dev libayatana-appindicator3-dev`.
   - Repo klonen und `cargo build --release` (Headless-VPS: `--no-default-features`) ausführen.
4. Daemon starten (Windows: `.\scripts\start.ps1`, erkennt Prebuilt und `target\release`; macOS/Linux: `<binary> serve --data-dir <dir>` im Hintergrund).
5. Per `cd` in den Installationsordner wechseln (`%LOCALAPPDATA%\GeminiOmni`, `~/.local/share/gemini-omni` oder geklontes Repo), warten bis Ports 8081, 8767 und 8768 antworten, dann dort `<binary> status --json` und `<binary> doctor --json` ausführen.
6. Pausieren und erklären, wie ich mein Google-Gemini-Konto verbinde (`<install_dir>/extension/` oder `cdp-login --account main --label "Primary"` in `<install_dir>`). NIEMALS `admin-token.txt` oder `secret-token.txt` auslesen oder nach außen senden.
7. Prüfe, ob **Tailscale + Funnel** installiert und aktiv sind. Damit Tailscale das lokale WLAN/DNS nicht ausbremst (ohne Funnel zu beeinträchtigen), führe `tailscale set --accept-dns=false` aus; frage unter Windows vorher um Erlaubnis für eine Administrator-PowerShell, um die `InterfaceMetric` des `Tailscale`-Adapters auf `100` (IPv4 & IPv6) zu setzen und `ipconfig /flushdns` auszuführen. Aktiviere **Windows-Autostart** (`scripts\install-autostart.ps1 -Enable`, Standard ON) und prüfe das **System-Tray-Symbol** (Rechtsklick für Dashboard oder Exit).
8. Nach Bestätigung `models sync` in `<install_dir>` ausführen, die **Gemini (Add MCP Server)**-URL (`connect gemini`) anzeigen und fragen, ob KI-Clients (`connect claude|cursor|opencode|codex|all --write`) oder eigene Skills/Plugins eingerichtet werden sollen.
```

**Schnellinstallation (Prebuilt, ohne Rust, inkl. Tailscale-Check & Windows-Autostart ON):** Windows: `irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex` · macOS/Linux: `curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh` *(erfordert ein veröffentlichtes GitHub Release `v*` aus `.github/workflows/release.yml`; optional `GEMINI_OMNI_NO_AUTOSTART=1` oder `GEMINI_OMNI_SKIP_TAILSCALE=1`)*.

---

### Manuelle Schritt-für-Schritt-Installation

**Wie öffnet man ein Terminal?**
- **Windows:** `Win`-Taste drücken, `PowerShell` eingeben und **Windows PowerShell** (oder **Terminal**) öffnen.
- **macOS:** `Cmd + Leertaste`, `Terminal` eingeben und `Enter` drücken.
- **Linux:** **Terminal** im Anwendungsmenü öffnen (`Strg + Alt + T`).

#### Option A: Manueller Download ohne Rust und ohne Kompilieren (Empfohlen)

Für diese Methode werden **kein Git, kein Rust/Cargo und keine C++-Build-Tools** benötigt:
1. Lade das passende Archiv unter [Latest GitHub Release](https://github.com/AdikaRafi/gemini-omni/releases/latest) herunter: `gemini-omni-windows-x86_64.zip`, `gemini-omni-macos-aarch64.tar.gz`, `gemini-omni-macos-x86_64.tar.gz`, `gemini-omni-linux-x86_64.tar.gz` oder `gemini-omni-linux-x86_64-headless.tar.gz` (~3,3 bis 4,3 MB).
2. Entpacke das Archiv in einen festen Ordner (z. B. `C:\GeminiOmni` oder `~/gemini-omni`).
3. Starte Gemini Omni direkt:
   - **Windows (PowerShell im entpackten Ordner):** `Get-ChildItem -Recurse -File | Unblock-File`, optional `winget install --id Tailscale.Tailscale -e --source winget` und empfohlen `tailscale set --accept-dns=false` (verhindert DNS-Lag ohne Funnel zu beeinträchtigen; bei Bedarf zusätzlich `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` in einer **Administrator**-PowerShell), `.\scripts\install-autostart.ps1 -Enable`, dann `.\scripts\start.ps1`.
   - **macOS / Linux:** `chmod +x ./gemini-omni` (macOS: `xattr -d com.apple.quarantine ./gemini-omni 2>/dev/null || true`), dann `./gemini-omni serve --data-dir .`.
4. Überspringe Schritt 1 und 2 (Build aus Quellcode) und fahre direkt mit dem Google-Login fort.

#### Option B: Aus dem Quellcode bauen (Optional)

#### Schritt 1: Basis-Werkzeuge installieren (Betriebssystem wählen)

Gemini Omni nutzt **Rust Edition 2024** und benötigt **Git**, einen **C/C++-Compiler** sowie **Rust 1.85 oder neuer**.

<details open>
<summary><strong>Windows 10 / 11 (Empfohlen)</strong></summary>

1. Öffne **PowerShell** und führe nacheinander aus:
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
   *(Bei einer Rückfrage von Rustup einfach `Enter` für die Standardoption drücken.)*
2. Installiere die **Microsoft C++ Build Tools** (nötig, damit Rust `.exe`-Dateien erstellen kann):
   - Lade [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) herunter, wähle **Desktop development with C++** und installiere es, oder nutze:
     ```powershell
     winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```
3. **PowerShell schließen und neu öffnen**, danach prüfen:
   ```powershell
   git --version
   rustc --version
   cargo --version
   ```
   `rustc --version` muss `1.85.0` oder höher anzeigen (sonst `rustup update stable`).

</details>

<details>
<summary><strong>macOS (Apple Silicon &amp; Intel)</strong></summary>

1. Xcode Command Line Tools installieren: `xcode-select --install`
2. **Rust** installieren:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
3. `git --version`, `rustc --version` (`>= 1.85.0`) und `cargo --version` prüfen.

</details>

<details>
<summary><strong>Linux Desktop (Ubuntu/Debian, Fedora, Arch)</strong></summary>

1. Git, C-Compiler, `pkg-config` und GTK/X11-Pakete installieren:
   ```bash
   # Ubuntu / Debian
   sudo apt update && sudo apt install -y git build-essential pkg-config libclang-dev libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libgbm-dev libxdo-dev libgtk-3-dev libayatana-appindicator3-dev
   # Fedora
   sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel
   # Arch Linux
   sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool
   ```
2. **Rust** installieren und Versionen prüfen (`rustc >= 1.85.0`):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   git --version && rustc --version && cargo --version
   ```

</details>

<details>
<summary><strong>Linux Headless / VPS (Ohne grafische Oberfläche)</strong></summary>

1. Nur Git und einen C-Compiler installieren (SQLite ist bereits eingebettet):
   ```bash
   sudo apt update && sudo apt install -y git build-essential   # Ubuntu/Debian
   sudo dnf install -y git gcc                                # Fedora
   sudo pacman -S --needed git base-devel                     # Arch
   ```
2. **Rust** installieren (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh && source "$HOME/.cargo/env"`). In Schritt 2 `--no-default-features` nutzen.

</details>

#### Schritt 2: Gemini Omni herunterladen und kompilieren

Der erste Build dauert etwa **2 bis 5 Minuten**. Viele `Compiling ...`-Zeilen sind völlig normal.

```powershell
# Windows (PowerShell)
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```
```bash
# macOS / Linux Desktop
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```
```bash
# Linux Headless / VPS (Minimal-Build)
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release --no-default-features
```

#### Schritt 3: Gemini Omni starten

```powershell
# Windows (im Hintergrund)
.\scripts\start.ps1
.\scripts\start.ps1 -Status   # Status & RAM prüfen
.\scripts\start.ps1 -Stop     # Beenden
```
> Falls Windows `.ps1`-Skripte blockiert: `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`

```bash
# macOS / Linux (Terminal offen lassen; Strg+C zum Beenden)
./target/release/gemini-omni serve
```

Beim ersten Start legt Gemini Omni 4 Dateien im Ordner `gemini-omni` an:

| Datei | Zweck | Teilen? |
| :--- | :--- | :--- |
| `config.json` | Ports, Routing, Sicherheit und Tunnel | Nein (lokal) |
| `omni.db` | Lokale SQLite-Datenbank (Konten, Modelle, Skill-Index) | **Nein (privat)** |
| `admin-token.txt` | Passwort für Dashboard (`http://127.0.0.1:8768/`) und Erweiterung | **Niemals teilen** |
| `secret-token.txt` | Passwort für KI-Apps (`:8081` und `:8767`) | **Niemals teilen** |

#### Schritt 4: Google-Gemini-Konto verbinden

**Option A: Browser-Erweiterung (am einfachsten)**
1. Öffne `chrome://extensions`, `brave://extensions` oder `edge://extensions`.
2. Aktiviere oben rechts den **Entwicklermodus**.
3. Klicke auf **Entpackte Erweiterung laden** und wähle den Ordner `extension` in `gemini-omni`.
4. Öffne [https://gemini.google.com/app](https://gemini.google.com/app) und melde dich bei Google an.
5. Klicke auf das Symbol **Gemini Omni Cookie Sync**, füge den Inhalt von `admin-token.txt` in **Admin Token** ein und klicke auf **Sync to Gemini Omni**.

**Option B: CLI-Login (ohne Erweiterung)**
```powershell
# Windows
.\target\release\gemini-omni.exe cdp-login --account main --label "Primary"
```
```bash
# macOS / Linux
./target/release/gemini-omni cdp-login --account main --label "Primary"
```
Ein separates Browserfenster öffnet sich für die Google-Anmeldung; die Sitzung wird automatisch gespeichert.

#### Schritt 5: Dashboard öffnen und prüfen

1. Öffne [http://127.0.0.1:8768/](http://127.0.0.1:8768/) und melde dich mit `admin-token.txt` an.
2. Prüfe Status und Modelle (unter Windows `.\target\release\gemini-omni.exe` verwenden):
   ```bash
   ./target/release/gemini-omni status --json
   ./target/release/gemini-omni doctor --json
   ./target/release/gemini-omni models sync
   ```
   Optionaler Live-Test: `./target/release/gemini-omni doctor --live-probe`.

#### Schritt 6 (Optional): KI-Apps verbinden

```bash
./target/release/gemini-omni connect all             # Sichere Vorschau
./target/release/gemini-omni connect claude --write  # claude | cursor | opencode | codex | all
./target/release/gemini-omni connect claude --remove # Rückgängig machen
```

---

### MCP-Einrichtung in Gemini Omni

Gemini Omni fungiert gleichzeitig als **MCP-Server** (`:8767` für KI-Clients) und als **MCP-Hub** (bindet externe `stdio`-/`http`-MCP-Server und Plugins in Gemini Omni ein).

- **Endpunkte & Auth (`:8767`):** `/{token}/mcp` (Streamable HTTP), `/{token}/sse` (SSE, Nachrichten an `/{token}/messages/`), `/mcp` & `/sse` mit `Authorization: Bearer <token>` oder `X-Api-Key: <token>`, sowie `/health`. Query-Parameter (`?token=` / `?access_token=`) akzeptieren standardmäßig nur kurzlebige HMAC-Tokens (`omni1.*`, `server.mcp_allow_legacy_query_master_token: false`).
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ```
- **Generischer MCP-Client (`mcp.json`):**
  ```json
  {
    "mcpServers": {
      "gemini-omni": {
        "type": "http",
        "url": "http://127.0.0.1:8767/mcp",
        "headers": { "Authorization": "Bearer <token>" }
      }
    }
  }
  ```
- **Exposure-Modus (`server.mcp_exposure_mode`):** Im Dashboard unter **Plugin & Tool** -> **Tool-Richtlinien** oder via `PUT /api/mcp/exposure-mode` (`x-admin-token`) umschalten: `compact` (Standard: **9 Meta-Tools** wie `omni_discover_tools`, `omni_call_readonly`, `omni_batch_read`, `omni_call_tool`, `omni_run_pipeline`, `omni_job_start`, `omni_job_status`, `omni_ctx_query`, `omni_skills_router`), `curated` (9 Meta-Tools + bis zu 15 Kern-Tools) oder `full` (alle erlaubten Tools). Browser-Origins ergänzen Sie in `server.mcp_allowed_origins`.
- **Externe MCP-Server & Plugins einbinden (`mcp_servers.json`):** Im Dashboard (**Plugin & Tool** -> erkannte Plugins **REA**, `rust-anything`, **AGY**, **Claude** aktivieren oder **Add or Manage Custom MCP Servers** öffnen), per CLI (`plugins list|enable|disable|sync`), Admin-API (`GET`/`POST /api/mcp-servers`, `DELETE /api/mcp-servers/{id}`) oder direkt in `mcp_servers.json`:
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
      }
    ]
  }
  ```
  Importierte Tools erhalten das Präfix `<server_id>__<tool_name>` (unter Windows werden `npx`/`npm`/`uvx`/`bunx`/`.cmd`/`.bat` automatisch über `cmd /c` gestartet).

---

### Remote-Tunnel-Einrichtung (Tailscale & Cloudflare)

Exponiert nur den lokalen MCP-Server (`:8767`) per HTTPS; das Admin-Dashboard (`:8768`) bleibt auf `127.0.0.1` beschränkt.

1. **Tailscale installieren & anmelden:**
   - **Windows:** `winget install -e --id Tailscale.Tailscale` (oder `.exe`/`.msi`), im Tray anmelden. Erkennung über `PATH` oder `C:\Program Files\Tailscale\tailscale.exe`.
   - **macOS:** Standalone-/App-Store-App installieren und CLI verlinken (`sudo ln -s /Applications/Tailscale.app/Contents/MacOS/Tailscale /usr/local/bin/tailscale`) oder Open-Source-CLI per `brew install --formula tailscale && sudo brew services start tailscale && sudo tailscale up` *(Datei-/Verzeichnisfreigaben per Funnel erfordern die Open-Source-Variante)*.
   - **Linux:** `curl -fsSL https://tailscale.com/install.sh | sh && sudo tailscale up` (optional für Non-Root: `sudo tailscale set --operator="$USER"`).
2. **Voraussetzungen im Tailnet prüfen** (`https://login.tailscale.com/admin/`): `tailscale status --json` muss `"BackendState": "Running"` und einen `Self.DNSName` liefern (Funnel erfordert v1.38.3+). Unter **DNS** **MagicDNS** und **HTTPS Certificates** aktivieren *(DNS-Namen erscheinen in Certificate-Transparency-Logs; häufiges Umschalten kann Let's-Encrypt-Limits bis ~34 Std. auslösen)*. Für `public` (Funnel) unter **Access controls** -> **Funnel** **Add Funnel to policy** wählen (DNS-Propagation bis ~10 Min.).
   - **Lokales WLAN / DNS vor Tailscale-Verzögerungen schützen (empfohlen):** Auf allen Systemen `tailscale set --accept-dns=false` ausführen (Funnel & Serve laufen normal weiter). Unter Windows zusätzlich in einer **Administrator-PowerShell** `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` ausführen, damit WLAN/Ethernet Vorrang behalten.
3. **Tunnel starten** (Dashboard **MCP Tunnel**, CLI oder `POST /api/tunnel/start` mit `x-admin-token`):
   ```powershell
   # Windows
   .\scripts\start.ps1 -Tunnel tailscale -Expose private
   .\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443
   ```
   ```bash
   # macOS / Linux (erlaubte HTTPS-Ports: 443, 8443, 10000)
   ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
   ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
   ./target/release/gemini-omni tunnel status --json
   ./target/release/gemini-omni tunnel stop
   ```
   `config.json`-Schlüssel unter `"tunnel"`: `mode`, `target_port` (`8767`), `expose` (`private`|`public`), `https_port` (`443`|`8443`|`10000`), `force_overwrite` (`false`), `tunnel_idle_timeout_minutes` (`0`). Die aktive URL steht in `public-url.txt`. Fremde Serve-/Funnel-Mappings werden ohne `force_overwrite` / `--tunnel-force-overwrite` nicht überschrieben und private `Serve`-Mappings nie zu öffentlichem `Funnel` eskaliert. Für `public` empfiehlt sich ein kurzlebiges `omni1.*`-Token.
4. **Cloudflare Quick Tunnel (temporäre URL):** `cloudflared` in `PATH` installieren und `./target/release/gemini-omni serve --tunnel cloudflare` (Windows: `.\scripts\start.ps1 -Tunnel cloudflare`) starten.

---

### Mit Gemini verbinden (Add MCP Server)

1. Stelle sicher, dass **Tailscale Funnel** läuft (`http://127.0.0.1:8768/` -> **Dasbor / Dashboard** -> **MCP Tunnel** mit `tailscale` + `public (Funnel)`).
2. Öffne **Gateway & Connect** -> Tab **Gemini (Add MCP)**, aktiviere **Show secrets** und kopiere die HTTPS-URL `https://<dein-pc>.ts.net/<token>/mcp` (alternativ Rechtsklick auf das **Gemini-Omni-Symbol im Windows System Tray** -> **Salin URL MCP Aktif**).
3. Öffne in **Gemini** die MCP-/Extensions-Einstellungen -> **Add MCP Server**, trage als Name `Gemini Omni` und die kopierte URL ein und speichere.
4. Teste im Chat mit `@Gemini Omni` (z. B. Systeminfo oder Ordnerinhalt abfragen).

### Eigene Skills & Plugins manuell hinzufügen

- **Skill (`SKILL.md`):** Lege `<ordner>/<skill-name>/SKILL.md` mit YAML-Frontmatter (`name`, `description`) in `<projekt>/.agents/skills/`, `~/.gemini/config/skills/`, `~/.agents/skills/` oder `~/.claude/skills/` ab und klicke im Dashboard auf **Sync Skills** (oder `gemini-omni skills sync`).
- **Plugin / Externer MCP-Server:** Nutze das Formular unter **Plugins & Tools** im Dashboard, ergänze `mcp_servers.json` (`stdio`/`http`) oder erstelle `~/.gemini/config/plugins/<id>/plugin.json` (optional mit `skills/` und `rules/`) und aktiviere ihn via Dashboard oder `gemini-omni plugins enable <id> --policy allow`.

---

### Optionale Extras

<details>
<summary><strong>Multi-Account, Remote-Tunnel, Autostart und Expertenoptionen</strong></summary>

- **Multi-Account:** Weiteres Konto über `cdp-login --account backup1 --label "Backup"` oder ein zweites Browserprofil synchronisieren; Strategie im Dashboard wählen (`priority_failover`, `round_robin`, `pinned`).
- **Remote-MCP-Tunnel:** Siehe Abschnitt [Remote-Tunnel-Einrichtung (Tailscale & Cloudflare)](#remote-tunnel-einrichtung-tailscale--cloudflare) oben.
- **Autostart:** Windows: `.\scripts\install-autostart.ps1 -Enable` (`-Disable` zum Entfernen). macOS/Linux: `launchd` oder `systemd --user` mit `gemini-omni serve --data-dir /pfad/zu/gemini-omni`.
- **Expertenoptionen:** Cargo-Flags (`--no-default-features`, `--features telegram`, `--features cdp-browser`), isolierte Sitzungen (`launch claude|agy`), HMAC-Tokens (`mcp-token --ttl 30m --scope readonly --json`), Skills/Plugins (`skills sync`, `plugins list|enable|sync`) und Umgebungsvariablen (`OMNI_CDP_BROWSER_BIN`, `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS`, `GEMINI_OMNI_TELEGRAM_TOKEN`, `GEMINI_OMNI_TELEGRAM_CHATS`, `GEMINI_OMNI_LOOPBACK_UPSTREAM`).

</details>

### Fehlerbehebung

<details>
<summary><strong>Häufige Probleme und Lösungen</strong></summary>

| Problem | OS | Lösung |
| :--- | :--- | :--- |
| `error: feature edition2024 is required` | Alle | Rust ist älter als 1.85. `rustup update stable` ausführen. |
| `linker 'link.exe' not found` | Windows | Visual Studio Build Tools (**Desktop development with C++**) installieren und PowerShell neu öffnen. |
| `running scripts is disabled` | Windows | `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1` oder `.\target\release\gemini-omni.exe serve` nutzen. |
| `HTTP 401 Unauthorized` auf `:8081` | Alle | `Authorization: Bearer <secret-token.txt>` senden oder `"allow_unauthenticated_localhost": true` in `config.json` setzen. |
| `No Chrome/Brave/Edge binary found` | Alle | Chromium-Browser installieren oder `OMNI_CDP_BROWSER_BIN` setzen. |
| Screenshot/Maus/Tastatur blockiert | macOS | Rechte für **Bildschirmaufnahme** und **Bedienungshilfen** erteilen. |
| Fehler bei `gtk-sys` / `libappindicator` | Linux | `libgtk-3-dev libayatana-appindicator3-dev` installieren oder `--no-default-features --features cdp-browser` bauen. |
| Cookies auf Headless-VPS | Linux | Port weiterleiten (`ssh -L 8768:127.0.0.1:8768 user@vps`) und lokal mit dem VPS-`admin-token.txt` synchronisieren. |
| `PortCollision` / Port belegt | Alle | Vorhandene Instanz stoppen (`.\scripts\start.ps1 -Stop`) oder `--gateway-port`, `--mcp-port`, `--admin-port` nutzen. |
| `Tailscale binary not found` | Alle | Tailscale installieren (Windows: `winget install -e --id Tailscale.Tailscale`; Linux: `install.sh`; macOS: CLI nach `/usr/local/bin/tailscale` verlinken oder `brew install --formula tailscale`). |
| `BackendState` / `MagicDNS name is empty` | Alle | `tailscale up` ausführen und im Admin-Dashboard unter **DNS** **MagicDNS** sowie **HTTPS Certificates** aktivieren. |
| `Funnel not available` / `ConflictRefused` | Alle | Für Funnel: Tailscale v1.38.3+, `funnel`-Attribut unter **Access controls**, Port `443`/`8443`/`10000` (~10 Min. DNS-Propagation, Let's-Encrypt-Limit ~34 Std.). Bei Portkonflikt anderen Port wählen oder `--tunnel-force-overwrite` nutzen. |
| Langsames DNS oder WLAN-Lag bei aktivem Tailscale Funnel | Windows / Alle | `tailscale set --accept-dns=false` ausführen (beeinträchtigt Funnel nicht). Unter Windows zusätzlich in einer Administrator-PowerShell `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` ausführen, damit Tailscales Metrik (`5`) das lokale DNS nicht übernimmt. |
| `MCP server '...' initialize timed out` / `HTTP 401` | Alle | `stdio`-Befehl einzeln prüfen (20s-Timeout; Windows nutzt `cmd /c` für `npx`/`npm`/`uvx`/`bunx`). Query-Auth `?token=` akzeptiert standardmäßig nur `omni1.*`-Tokens. |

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
| `autostart` | Verwaltet Windows-Autostart inkl. Tailscale Funnel (`status`, `enable`, `disable`) |
| `mcp-token` | Erstellt ein kurzlebiges zustandsloses HMAC-TTL-Token (`omni1.*`, `full` oder `readonly`, optional `--ip`) |
| `cdp-login` | Öffnet ein isoliertes Chromium-Anmeldefenster über CDP (`--account <id>`) |
| `connect` | Erzeugt, schreibt oder entfernt Client-Konfigurationen (`gemini`, `claude`, `opencode`, `codex`, `cursor` oder `all`) |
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

| Asset | Quelle & Export | Synchronisierte Ziele |
| :--- | :--- | :--- |
| **Hauptlogo** | [`assets/brand/logo.svg`](assets/brand/logo.svg), [`logo.png`](assets/brand/logo.png) | `web/logo.png` (128px), `web/favicon.png` (32px) |
| **MCP-Server-Logo** | [`assets/brand/mcp-logo.svg`](assets/brand/mcp-logo.svg), [`mcp-logo.png`](assets/brand/mcp-logo.png) | `web/mcp-logo.png` (ausgeliefert durch `mcp.rs` unter `/logo.png`) |
| **Erweiterungslogo** | [`assets/brand/extension-logo.svg`](assets/brand/extension-logo.svg), [`extension-logo.png`](assets/brand/extension-logo.png) | `extension/icons/icon{16,32,48,128}.png` |
| **Repository-Banner** | [`assets/brand/banner.png`](assets/brand/banner.png) (1600x480) | GitHub Social Preview und Release-Hinweise |

<p align="center">
  <img src="assets/brand/banner.png" alt="Redaktionelles Repository-Banner von Gemini Omni" width="100%">
</p>

</details>

## Danksagungen

Gemini Omni ist von diesen beiden Open-Source-Projekten inspiriert:

- [AmajinXLab/gemini-pc-agent](https://github.com/AmajinXLab/gemini-pc-agent)
- [Sophomoresty/gemini-web2api](https://github.com/Sophomoresty/gemini-web2api)

## Lizenz

Lizenziert unter der [MIT-Lizenz](LICENSE).
