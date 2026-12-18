<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/hero-light.svg">
    <img src="assets/readme/hero-light.svg" alt="Gemini Omni: demonio Rust para pasarela Gemini Web2API, servidor MCP local de PC y Admin SPA" width="100%">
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
  <a href="README.de.md">Deutsch</a> |
  <a href="README.fr.md">Français</a> |
  <strong>Español</strong>
</p>

# Gemini Omni

**Gemini Omni** compila en un único demonio Rust que reúne una pasarela Gemini Web2API multicuenta (`:8081`), un servidor MCP local de PC (`:8767`) con túnel opcional por Tailscale o Cloudflare, una Admin SPA incrustada en el binario mediante `rust-embed` (`:8768`) y búsqueda `SKILL.md` sobre SQLite FTS5.

> **Aviso de plataforma y condiciones:** Gemini Omni está diseñado **Windows-first** (`win32job`, Windows UI Automation, scripts de PowerShell y CI en Windows), y también compila desde código fuente en **macOS** y **Linux** (escritorio o servidor headless). La pasarela Web2API envía solicitudes usando cookies de sesión del navegador; úsala con responsabilidad y bajo tu propio riesgo respecto a los Términos de Servicio del proveedor.

## Contenido

- [Vista previa del panel](#vista-previa-del-panel)
- [Capacidades](#capacidades)
- [Matriz de compatibilidad de sistemas operativos](#matriz-de-compatibilidad-de-sistemas-operativos)
- [Guía de instalación (De 0 a Avanzado)](#guía-de-instalación-de-0-a-avanzado)
  - [Nivel 1: Principiante (Desde cero)](#nivel-1-principiante-desde-cero)
  - [Nivel 2: Intermedio (Clientes IA, Multicuenta, Túneles, Inicio automático)](#nivel-2-intermedio-clientes-ia-multicuenta-túneles-inicio-automático)
  - [Nivel 3: Avanzado (Feature flags, MCP Zero-Trust, Variables de entorno, Operación)](#nivel-3-avanzado-feature-flags-mcp-zero-trust-variables-de-entorno-operación)
  - [Solución de problemas de instalación](#solución-de-problemas-de-instalación)
- [Servicios y puertos](#servicios-y-puertos)
- [Arquitectura](#arquitectura)
- [Comandos CLI](#comandos-cli)
- [Uso de la pasarela API](#uso-de-la-pasarela-api)
- [Seguridad y mantenimiento](#seguridad-y-mantenimiento)
- [Licencia](#licencia)

## Vista previa del panel

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Panel local Admin SPA de Gemini Omni (datos de demostración saneados)" width="100%">
</p>

<sub>Captura estática con datos de telemetría de demostración saneados en modo oscuro: tarjetas de pool multicuenta, tráfico de 24h, métricas RAM/CPU/skills y estado del túnel.</sub>

## Capacidades

- **68 herramientas locales de PC integradas** en 14 categorías (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` y `Skills`).
- **Pool multicuenta y conmutación por error** con etiquetas de nivel, enrutamiento por prioridad, recuperación tras enfriamiento 429/401, límites suaves horarios/diarios y sincronización de cookies mediante extensión de navegador.
- **Hub de plugins MCP externos** con descubrimiento progresivo de `SKILL.md` respaldado por SQLite FTS5 (`porter unicode61` y `trigram`).
- **Valores fail-closed por defecto en `v0.6.1`:** tokens HMAC TTL con alcance (`omni1.*`), análisis del último `X-Forwarded-For` en proxies loopback, rutas de sistema/secretos bloqueadas, cola de aprobación, instantáneas de deshacer y censura con `SecretScrubber`.

## Matriz de compatibilidad de sistemas operativos

Basada directamente en el código fuente (`Cargo.toml`, `crates/*`, `.github/workflows/ci.yml`):

| Sistema operativo | Nivel de soporte | Funciones incluidas | Notas y límites por plataforma |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Tier 1 (Principal y CI)** | Demonio completo, 68 herramientas, aislamiento `win32job`, UI Automation (`inspect_ui`, `click_element`), bandeja del sistema, `cdp-login`, scripts PowerShell (`start.ps1`, `install-autostart.ps1`, `swap-restart.ps1`, `cutover-to-prod.ps1`) | Probado en GitHub Actions (`windows-latest`). Requiere Microsoft C++ Build Tools para el enlazador MSVC. |
| **macOS (Apple Silicon / Intel)** | **Tier 2 (Desde código fuente)** | Demonio base (`serve`), pasarela LLM (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 integrado, `connect`, `launch`, `relay`, `mcp-token`, túnel Tailscale/Cloudflare, `cdp-login` (detecta Chrome/Brave/Chromium/Edge en `/Applications`) | `inspect_ui`/`click_element` (UIA) y `win32job` son exclusivos de Windows. Los scripts PowerShell no aplican (ejecutar el binario directo o con `launchd`). Las herramientas de pantalla y teclado/ratón (`xcap`/`enigo`) requieren permisos de Grabación de pantalla y Accesibilidad. |
| **Linux Escritorio (X11 / Wayland)** | **Tier 2 (Desde código fuente)** | Demonio base, pasarela LLM, MCP, Admin SPA, SQLite FTS5 integrado, `cdp-login` (detecta `/usr/bin/google-chrome`, `brave-browser`, `chromium`), `open_application` (`xdg-open`), lectura RSS `/proc/self/statm` | `inspect_ui`/`click_element` (UIA) y `win32job` son exclusivos de Windows. La compilación con el feature `tray` por defecto requiere cabeceras de desarrollo GTK3 y AppIndicator. |
| **Linux Headless / VPS** | **Tier 2 (Compilación mínima)** | Pasarela LLM (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 integrado, `mcp-token`, túnel Tailscale/Cloudflare, `telegram` opcional | Compila con `--no-default-features` para omitir `tray-icon` y librerías gráficas. Sincroniza cookies mediante túnel SSH hacia `127.0.0.1:8768`. |

---

## Guía de instalación (De 0 a Avanzado)

### Nivel 1: Principiante (Desde cero)

Gemini Omni utiliza **Rust Edition 2024** y requiere **Rust 1.85 o superior** (`rustc --version`).

#### Paso 0: Instalar requisitos previos

<details open>
<summary><strong>Windows 10 / 11 (Recomendado)</strong></summary>

1. Abre **PowerShell** e instala Git y Rustup:
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
2. Instala **Microsoft C++ Build Tools** (carga **Desarrollo para el escritorio con C++**):
   ```powershell
   winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
3. Cierra y vuelve a abrir PowerShell, luego verifica (`rustc` >= `1.85.0`):
   ```powershell
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>macOS (Apple Silicon e Intel)</strong></summary>

```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
git --version && rustc --version && cargo --version
```

</details>

<details>
<summary><strong>Linux Escritorio y VPS Headless</strong></summary>

```bash
# Ubuntu / Debian (Escritorio con tray/GUI)
sudo apt update && sudo apt install -y git build-essential pkg-config libgtk-3-dev libayatana-appindicator3-dev libxdo-dev

# Ubuntu / Debian (VPS Headless)
sudo apt update && sudo apt install -y git build-essential

# Fedora (Escritorio)
sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel

# Arch Linux (Escritorio)
sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool

# Instalar Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

</details>

#### Paso 1: Clonar y compilar

```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni

# Compilación estándar (Windows / macOS / Linux Escritorio)
cargo build --release

# O compilación mínima para Linux Headless / VPS
cargo build --release --no-default-features
```

Binario resultante: `target\release\gemini-omni.exe` (Windows) o `./target/release/gemini-omni` (macOS/Linux).

#### Paso 2: Iniciar el demonio

```powershell
# Windows (segundo plano)
.\scripts\start.ps1
.\scripts\start.ps1 -Status
.\scripts\start.ps1 -Stop
```

```bash
# macOS / Linux (primer plano)
./target/release/gemini-omni serve
```

En el primer arranque se crean `config.json`, `omni.db`, `admin-token.txt` (panel y extensión) y `secret-token.txt` (pasarela y MCP). Mantén privados ambos archivos de tokens.

#### Paso 3: Vincular tu primera cuenta de Google Gemini

- **Opción A (Extensión `extension/`):** Abre `chrome://extensions` (o `brave://extensions` / `edge://extensions`), activa el **Modo de desarrollador**, pulsa **Cargar descomprimida** y elige `extension/`. Inicia sesión en `https://gemini.google.com/app`, abre el popup **Gemini Omni Cookie Sync**, pega `admin-token.txt` y pulsa **Sync to Gemini Omni**.
- **Opción B (Inicio CDP por CLI):** Ejecuta `./target/release/gemini-omni cdp-login --account main --label "Primary"` e inicia sesión en la ventana aislada de Chromium.

#### Paso 4: Abrir el panel y verificar

Abre `http://127.0.0.1:8768/`, inicia sesión con `admin-token.txt` y ejecuta:

```bash
./target/release/gemini-omni status --json
./target/release/gemini-omni doctor --json
./target/release/gemini-omni models sync
```

---

### Nivel 2: Intermedio (Clientes IA, Multicuenta, Túneles, Inicio automático)

- **Conectar clientes IA automáticamente (`connect`):**
  ```bash
  ./target/release/gemini-omni connect all              # Vista previa segura (secretos ocultos)
  ./target/release/gemini-omni connect claude --write   # claude | opencode | codex | cursor | all
  ./target/release/gemini-omni connect claude --remove  # Eliminación limpia
  ```
- **Lanzamiento aislado y relays de subagentes (`launch`, `relay`):**
  ```bash
  ./target/release/gemini-omni launch claude --dry-run
  ./target/release/gemini-omni launch claude
  ./target/release/gemini-omni relay install --target antigravity
  ```
- **Pool multicuenta:** Añade cuentas extra mediante **Sync All Tabs** o `cdp-login --account backup1` y configura `gateway.routing_strategy` (`priority_failover`, `round_robin`, `pinned`) en la Admin SPA.
- **Acceso MCP remoto con túnel:**
  ```bash
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
  ./target/release/gemini-omni serve --tunnel cloudflare
  ./target/release/gemini-omni tunnel status --json
  ```
- **Inicio automático por sistema operativo:**
  - **Windows:** `.\scripts\install-autostart.ps1 -Enable` (desactivar con `-Disable`).
  - **macOS:** Crea `~/Library/LaunchAgents/com.gemini-omni.plist` apuntando a `gemini-omni serve --data-dir <ruta>` y cárgalo con `launchctl load -w`.
  - **Linux:** Crea `~/.config/systemd/user/gemini-omni.service` y actívalo con `systemctl --user enable --now gemini-omni` (en VPS añade `loginctl enable-linger "$USER"`).

---

### Nivel 3: Avanzado (Feature flags, MCP Zero-Trust, Variables de entorno, Operación)

- **Cargo feature flags:** Por defecto se compilan `cdp-browser`, `tray` y `telegram`. Para servidores mínimos usa `--no-default-features` (y añade `--features telegram` o `--features cdp-browser` si lo necesitas).
- **Tokens MCP Zero-Trust HMAC TTL (`mcp-token`):**
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ./target/release/gemini-omni mcp-token --ttl 2h --scope full --ip 203.0.113.10 --json
  ```
- **Skills y plugins MCP externos:** `skills sync`, `skills search "<consulta>"`, `plugins list`, `plugins enable <id>`, `plugins sync`.
- **Variables de entorno:** `OMNI_CDP_BROWSER_BIN` (ruta al navegador), `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS` (intervalo SQLite), `GEMINI_OMNI_TELEGRAM_TOKEN`, `GEMINI_OMNI_TELEGRAM_CHATS`, `GEMINI_OMNI_LOOPBACK_UPSTREAM`.
- **Actualizaciones y mantenimiento SQLite:** En Windows están disponibles `scripts/swap-restart.ps1` y `scripts/cutover-to-prod.ps1`. Compactación manual WAL:
  ```bash
  curl -X POST "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" \
    -H "x-admin-token: $(cat admin-token.txt)"
  ```

### Solución de problemas de instalación

<details>
<summary><strong>Problemas frecuentes por sistema operativo</strong></summary>

| Problema | OS | Solución |
| :--- | :--- | :--- |
| `feature edition2024 is required` | Todos | Rust es anterior a 1.85. Ejecuta `rustup update stable`. |
| `linker 'link.exe' not found` | Windows | Instala Visual Studio Build Tools con **Desarrollo para el escritorio con C++**. |
| `running scripts is disabled` | Windows | Ejecuta `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`. |
| `HTTP 401 Unauthorized` en `:8081` | Todos | Desde `v0.6.1`, `:8081` es fail-closed. Envía `Authorization: Bearer <secret-token.txt>`. |
| Fallan capturas o control de entrada | macOS | Concede **Grabación de pantalla** y **Accesibilidad** en Ajustes del Sistema. |
| Error en `gtk-sys` / `libappindicator` | Linux | Instala `libgtk-3-dev libayatana-appindicator3-dev` o compila con `--no-default-features`. |
| Sincronizar cookies en VPS Headless | Linux | Reenvía el puerto (`ssh -L 8768:127.0.0.1:8768 user@vps`) y sincroniza desde tu navegador local usando el `admin-token.txt` del VPS. |

</details>

---

## Servicios y puertos

| Símbolo | Servicio | Dirección | Propósito |
| :---: | :--- | :--- | :--- |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo general de Gemini Omni"> | **Pasarela LLM** | `http://127.0.0.1:8081` | Endpoints OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`, `/v1/messages/count_tokens`), Google (`/v1beta/models`) y `/v1/agent/run` con pool multicuenta, conmutación 429/401 y hasta 6 imágenes adjuntas por solicitud. |
| <img src="assets/brand/mcp-logo.svg" width="28" height="28" alt="Logo del servidor MCP de Gemini Omni"> | **Servidor MCP PC** | `http://127.0.0.1:8767` | Streamable HTTP (`/mcp`, `/{token}/mcp`), SSE (`/sse`, `/{token}/sse`), metadatos de icono (`/logo.png`) y `/health` mínimo sin autenticación para herramientas locales de PC y plugins MCP externos. |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo Admin SPA de Gemini Omni"> | **Admin SPA y Agente** | `http://127.0.0.1:8768` | Panel exclusivo en localhost (activos incrustados vía `rust-embed`) para enrutamiento, límites de uso, plugins, skills, alcance de acceso, aprobaciones, instantáneas de deshacer y chat de agente local. |
| <img src="assets/brand/extension-logo.svg" width="28" height="28" alt="Logo de la extensión Cookie Sync de Gemini Omni"> | **Extensión Cookie Sync** | `extension/` (MV3) | Extensión Chromium (`v3.0.0`) que sincroniza cookies multicuenta de Google, tokens XSRF y niveles de modelos Gemini detectados directamente con `127.0.0.1:8768`. |

## Arquitectura

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/architecture-light.svg">
    <img src="assets/readme/architecture-light.svg" alt="Arquitectura de workspace de 7 crates de Gemini Omni" width="100%">
  </picture>
</p>

El workspace incluye 7 crates: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills` y `omni-tools`.

## Comandos CLI

| Comando | Resumen |
| :--- | :--- |
| `serve` | Inicia la pasarela (`:8081`), MCP (`:8767`) y Admin (`:8768`) en un solo demonio |
| `doctor` | Comprueba disponibilidad del entorno, SQLite FTS5 y raíces locales AGY (`--json`, `--live-probe`) |
| `status` | Muestra disponibilidad y versión del demonio (`--json`) |
| `skills` | Sincroniza y busca AGY / Open Agent Skills indexados en SQLite FTS5 (`sync`, `search`) |
| `plugins` | Descubre, activa, desactiva y sincroniza plugins externos (REA, `rust-anything`, AGY, Claude) |
| `models` | Inspecciona o sincroniza modelos Gemini Web por cuenta en `omni.db` (`sync`, `list`) |
| `tunnel` | Inspecciona o detiene el túnel MCP de Tailscale o Cloudflare (`status`, `stop`) |
| `mcp-token` | Emite un token HMAC TTL sin estado (`omni1.*`, `full` o `readonly`, `--ip` opcional) |
| `cdp-login` | Abre una ventana aislada de Chromium vía CDP (`--account <id>`) |
| `connect` | Genera, escribe o elimina configuraciones de cliente (`claude`, `opencode`, `codex`, `cursor` o `all`) |
| `launch` | Inicia `claude` o `agy` en un entorno aislado de Gemini Omni (`--dry-run` compatible) |
| `relay` | Instala archivos de relevo de subagentes sensibles al nivel para `antigravity` o `claude` |

## Uso de la pasarela API

Desde `v0.6.1`, `:8081` es **fail-closed por defecto**: cuando `gateway.api_keys` está vacío, `gateway.allow_unauthenticated_localhost` permanece en `false`, por lo que los clientes deben enviar el token de `secret-token.txt` (o activar explícitamente `gateway.allow_unauthenticated_localhost = true` en `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Hola"}]}'
```

<details>
<summary>Ejemplos SDK Python OpenAI y API Google Gemini</summary>

```python
from pathlib import Path
from openai import OpenAI

api_key = Path("secret-token.txt").read_text().strip()
client = OpenAI(base_url="http://127.0.0.1:8081/v1", api_key=api_key)
resp = client.chat.completions.create(
    model="gemini-4-neon@think=medium",
    messages=[{"role": "user", "content": "Resume el espacio de trabajo actual."}],
)
print(resp.choices[0].message.content)
```

Para clientes compatibles con Gemini, apunta la URL base a `http://127.0.0.1:8081` y llama a `/v1beta/models/{model}:generateContent` con `x-goog-api-key`.

</details>

## Seguridad y mantenimiento

- **Control de acceso MCP:** Tokens HMAC-SHA256 TTL con alcance (`omni1.*`, `readonly` o `full`, vinculación IP opcional), análisis del `X-Forwarded-For` válido más a la derecha solo cuando el par TCP directo es loopback (`127.0.0.1` o `::1`), CORS `Origin` estricto y `Fail2BanStore`.
- **Autenticación fail-closed y rotación atómica:** Admin TOTP rechaza el inicio de sesión con HTTP `503` si está activado y `admin-totp.txt` falta o está vacío. La rotación de emergencia reescribe tokens de forma atómica y actualiza `SecretScrubber`.
- **Controles de rutas y herramientas:** Los directorios protegidos del sistema y archivos secretos (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`, `config.json`, `omni.db`) están bloqueados. Las herramientas destructivas exigen aprobación y crean instantáneas de deshacer, mientras `SecretScrubber` censura tokens en registros y salidas.

<details>
<summary>Activos de marca e identidad visual (<code>assets/brand/</code>)</summary>

Todos los iconos y banners siguen el sistema de diseño del repositorio ([`design.md`](design.md) y [`assets/brand/DESIGN_PHILOSOPHY.md`](assets/brand/DESIGN_PHILOSOPHY.md)): Obsidian (`#13161D`), Warm Paper (`#F4F5F7`), Terracotta (`#C2410C` / `#EA580C`), Teal (`#0F766E` / `#14B8A6`) y Amber (`#B45309` / `#F59E0B`).

| Activo | Fuente y exportación | Destinos sincronizados |
| :--- | :--- | :--- |
| **Logo general** | [`assets/brand/logo.svg`](assets/brand/logo.svg), [`logo.png`](assets/brand/logo.png) | `web/logo.png` (128px), `web/favicon.png` (32px) |
| **Logo servidor MCP** | [`assets/brand/mcp-logo.svg`](assets/brand/mcp-logo.svg), [`mcp-logo.png`](assets/brand/mcp-logo.png) | `web/mcp-logo.png` (servido por `mcp.rs` en `/logo.png`) |
| **Logo extensión** | [`assets/brand/extension-logo.svg`](assets/brand/extension-logo.svg), [`extension-logo.png`](assets/brand/extension-logo.png) | `extension/icons/icon{16,32,48,128}.png` |
| **Banner del repositorio** | [`assets/brand/banner.png`](assets/brand/banner.png) (1600x480) | Vista previa social en GitHub y notas de versión |

<p align="center">
  <img src="assets/brand/banner.png" alt="Banner editorial del repositorio Gemini Omni" width="100%">
</p>

</details>

## Licencia

Bajo la [Licencia MIT](LICENSE).
