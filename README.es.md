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
  <a href="https://github.com/AdikaRafi/gemini-omni/releases/latest"><img src="https://img.shields.io/github/v/release/AdikaRafi/gemini-omni?style=flat-square&color=0F766E&label=release" alt="Última versión"></a>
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

| Sección | Enfoque principal | Ideal para |
| :--- | :--- | :--- |
| [Vista previa del panel](#vista-previa-del-panel) | Panel Control Plane local (sin chat de agente local) | Primer vistazo |
| [Capacidades](#capacidades) | 68 herramientas PC, multicuenta, Funnel, System Tray, skills FTS5 | Resumen |
| [Matriz de compatibilidad de sistemas operativos](#matriz-de-compatibilidad-de-sistemas-operativos) | Windows (Tier 1), macOS, Linux Desktop y VPS Headless | Comprobar SO |
| [Guía de instalación (Desde cero)](#guía-de-instalación-desde-cero) | Prompt para agente IA, instalador 1 línea y pasos manuales | Inicio rápido |
| [Conectar con Gemini (Add MCP Server)](#conectar-con-gemini-add-mcp-server) | Registrar la URL HTTPS de Tailscale Funnel dentro de Gemini | Usuarios Gemini |
| [Añadir Skills y Plugins manualmente](#añadir-skills-y-plugins-manualmente) | Crear `SKILL.md`, editar `mcp_servers.json` o `plugin.json` | Personalización |
| [Configuración de MCP en Gemini Omni](#configuración-de-mcp-en-gemini-omni) | Endpoints, modos de exposición y clientes IA (Claude, Codex, OpenCode, Cursor) | Setup clientes |
| [Configuración del túnel remoto (Tailscale y Cloudflare)](#configuración-del-túnel-remoto-tailscale-y-cloudflare) | Tailscale Funnel por defecto (`https://*.ts.net`) y Cloudflare | Acceso HTTPS |
| [Opciones adicionales](#opciones-adicionales) | Multicuenta, auto-inicio Windows, System Tray Exit y opciones | Ajuste avanzado |
| [Solución de problemas](#solución-de-problemas) | Errores frecuentes de Tailscale, Funnel, SmartScreen y puertos | Recuperación |
| [Servicios y puertos](#servicios-y-puertos) | Mapa de puertos (`:8081`, `:8767`, `:8768`) | Referencia |
| [Arquitectura](#arquitectura) | Diagrama del workspace Rust de 7 crates | Contribuidores |
| [Comandos CLI](#comandos-cli) | Todos los subcomandos `gemini-omni` (`autostart`, `connect`, etc.) | Automatización |
| [Uso de la pasarela API](#uso-de-la-pasarela-api) | Ejemplos OpenAI / Anthropic / Gemini API | Integración |
| [Seguridad y mantenimiento](#seguridad-y-mantenimiento) | Fail-closed por defecto, tokens TTL y mantenimiento SQLite | Revisión |
| [Licencia](#licencia) | Licencia MIT | Legal |

## Vista previa del panel

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/dashboard.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/dashboard-light.png">
    <img src="assets/readme/dashboard.png" alt="Panel local Admin SPA de Gemini Omni en modo oscuro y claro adaptativo (datos de demostración saneados)" width="100%">
  </picture>
</p>

<sub>Vista previa adaptativa en modo oscuro/claro con datos de telemetría saneados: tarjetas de pool multicuenta, tráfico de 24h, métricas RAM/CPU/skills y estado del túnel.</sub>

<table>
  <tr>
    <td width="50%">
      <img src="assets/readme/connect-gemini.png" alt="Panel Conectar clientes IA de Gemini Omni con Gemini Add MCP Server" width="100%">
      <br><sub><strong>Conectar clientes IA</strong>: Configuraciones listas para Gemini Add MCP Server, Claude Code, Cursor, OpenCode y Codex.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/skills-fts5.png" alt="Registro de Skills de Gemini Omni con búsqueda SQLite FTS5" width="100%">
      <br><sub><strong>Registro de Skills (FTS5)</strong>: Indexación local de <code>SKILL.md</code> con búsqueda de texto completo y trigramas.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="assets/readme/plugins-mcp.png" alt="Hub de plugins MCP de Gemini Omni con esquemas en caché y sesiones stdio bajo demanda" width="100%">
      <br><sub><strong>Hub de Plugins MCP</strong>: Esquemas de herramientas en disco con arranque stdio bajo demanda y cierre por inactividad.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/usage-limits.png" alt="Vista de uso y límites multicuenta de Gemini Omni" width="100%">
      <br><sub><strong>Uso y Límites</strong>: Seguimiento de cuotas multicuenta, desglose de latencia y conmutación por error automática.</sub>
    </td>
  </tr>
</table>

## Capacidades

- **Huella nativa en Rust ultra ligera (`v0.6.4`):** Binario único con `lto = "fat"` (~7,1 MB; ~7,4 MB paquete completo con Admin SPA, extensión y scripts), sin sobrecarga de Electron ni WebView2.
- **Hub MCP bajo demanda y Win32 Job Object Reaper:** Guarda esquemas `tools/list` en `mcp_tool_cache.json` (0 procesos Node.js/Python en reposo), lanza plugins stdio solo cuando se invocan y cierra árboles de procesos inactivos tras 120s (`server.mcp_stdio_idle_timeout_secs`).
- **SQLite autocompactable y almacenamiento acotado:** Límite WAL de 2 MB (`journal_size_limit`), optimización automática de segmentos FTS5 (`optimize`) + `VACUUM` y presupuesto total de `undo/` de 8 MB.
- **Siempre listo en Windows:** Auto-inicio de Windows activado por defecto con reintento de Tailscale Funnel (`https://*.ts.net`) e icono nativo en la bandeja del sistema (abrir panel, copiar URL MCP y salida limpia).
- **Control Plane enfocado (sin chat local):** Panel dedicado a **Skills (FTS5)**, **Plugins MCP**, **Pool multicuenta** y **AI Gateway Connect** (`Gemini Add MCP Server`, Claude Code, OpenCode, Codex, Cursor).
- **68 herramientas locales de PC integradas** en 14 categorías (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` y `Skills`).
- **Valores fail-closed por defecto:** Tokens HMAC TTL con alcance (`omni1.*`), análisis del último `X-Forwarded-For`, rutas de sistema/secretos bloqueadas, cola de aprobación, instantáneas de deshacer y `SecretScrubber`.

### Huella medida (v0.6.4)

| Métrica | Valor medido | Desglose / Notas |
| :--- | :--- | :--- |
| **RAM del demonio (Reposo)** | **9,28 MB WS** (`11,23 MB` privada) | Baja a **1,57 MB WS** (`12,01 MB` privada; `12,05 MB` con `conhost.exe`) tras mantenimiento; `0` procesos Node.js/Python en reposo |
| **Paquete de release (Dist)** | **7,41 MB** | `gemini-omni.exe` `7,09 MB` (`lto = "fat"`), `web/` `0,25 MB`, `extension/` `0,04 MB`, `scripts/` `0,03 MB` |
| **Datos runtime (tras Vacuum)** | **3,04 MB** | `omni.db` `2,24 MB` (`274` skills FTS5), `mcp_tool_cache.json` `0,45 MB`, `undo/` `0,23 MB`, `logs/` `0,10 MB`, `omni.db-wal` `0 MB` |
| **Huella total en disco** | **10,45 MB** | Distribución + datos runtime activos medidos en Windows 11 x64 |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/benchmark-ram.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/benchmark-ram-light.png">
    <img src="assets/readme/benchmark-ram.png" alt="Benchmark de memoria RAM y disco de Gemini Omni v0.6.4 en Windows 11 x64" width="100%">
  </picture>
</p>

<sub>Huella medida de RAM y disco en v0.6.4 sobre Windows 11 x64: 9,28 MB Working Set en reposo (1,57 MB tras trim), 0 procesos Node.js/Python en reposo y 10,45 MB totales en disco.</sub>

## Matriz de compatibilidad de sistemas operativos

Basada directamente en el código fuente (`Cargo.toml`, `crates/*`, `.github/workflows/ci.yml`):

| Sistema operativo | Nivel de soporte | Funciones incluidas | Notas y límites por plataforma |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Tier 1 (Principal y CI)** | Demonio completo, 68 herramientas, aislamiento `win32job`, UI Automation (`inspect_ui`, `click_element`), bandeja del sistema, `cdp-login`, scripts PowerShell (`start.ps1`, `install-autostart.ps1`, `swap-restart.ps1`, `cutover-to-prod.ps1`) | Probado en GitHub Actions (`windows-latest`). Requiere Microsoft C++ Build Tools para el enlazador MSVC. |
| **macOS (Apple Silicon / Intel)** | **Tier 2 (Desde código fuente)** | Demonio base (`serve`), pasarela LLM (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 integrado, `connect`, `launch`, `relay`, `mcp-token`, túnel Tailscale/Cloudflare, `cdp-login` (detecta Chrome/Brave/Chromium/Edge en `/Applications`) | `inspect_ui`/`click_element` (UIA) y `win32job` son exclusivos de Windows. Los scripts PowerShell no aplican (ejecutar el binario directo o con `launchd`). Las herramientas de pantalla y teclado/ratón (`xcap`/`enigo`) requieren permisos de Grabación de pantalla y Accesibilidad. |
| **Linux Escritorio (X11 / Wayland)** | **Tier 2 (Desde código fuente)** | Demonio base, pasarela LLM, MCP, Admin SPA, SQLite FTS5 integrado, `cdp-login` (detecta `/usr/bin/google-chrome`, `brave-browser`, `chromium`), `open_application` (`xdg-open`), lectura RSS `/proc/self/statm` | `inspect_ui`/`click_element` (UIA) y `win32job` son exclusivos de Windows. La compilación con el feature `tray` por defecto requiere cabeceras de desarrollo GTK3 y AppIndicator. |
| **Linux Headless / VPS** | **Tier 2 (Compilación mínima)** | Pasarela LLM (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 integrado, `mcp-token`, túnel Tailscale/Cloudflare, `telegram` opcional | Compila con `--no-default-features` para omitir `tray-icon` y librerías gráficas. Sincroniza cookies mediante túnel SSH hacia `127.0.0.1:8768`. |

---

## Guía de instalación (Desde cero)

**No necesitas** experiencia previa con Rust ni con servidores para instalar Gemini Omni. Con una **release precompilada**, solo ocupa **~10 MB** **sin Rust ni compilador C++**. Compilar desde el código fuente (opción de respaldo) tarda unos **10 a 15 minutos** y ~**5 a 12 GB** en Windows.

### Forma más rápida: Deja que un agente IA lo instale

Si ya usas un agente de programación IA (**Claude Code**, **Cursor**, **Antigravity**, **OpenCode** o **Codex**), copia y pega este prompt en tu chat. El agente revisará tu sistema, instalará lo que falte, compilará Gemini Omni y se detendrá cuando toque iniciar sesión en Google.

```text
Por favor instala y configura Gemini Omni (https://github.com/AdikaRafi/gemini-omni) en mi equipo.

Sigue estos pasos con cuidado y explícame lo que haces en lenguaje sencillo:
1. Detecta mi sistema operativo (Windows, macOS, Linux Escritorio o VPS Linux sin interfaz) y la arquitectura de CPU.
2. **Usa primero la release precompilada (sin Rust ni C++, ~10 MB):**
   - Usa las URLs directas en https://github.com/AdikaRafi/gemini-omni/releases/latest (evita los límites de `api.github.com`; verifica SHA256 con `SHA256SUMS.txt`).
   - Windows (x86_64): `irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex` (ruta por defecto `%LOCALAPPDATA%\GeminiOmni`).
   - macOS / Linux (x86_64): `curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh` (VPS headless: `| GEMINI_OMNI_HEADLESS=1 sh`; por defecto `~/.local/share/gemini-omni`; en macOS `xattr -d com.apple.quarantine` si hace falta).
   - Si se instala bien, salta el paso 3.
3. **Alternativa (compilar SOLO si aún no hay release compatible, ej. HTTP 404, o si te lo pido):**
   - Revisa/instala Git, Rust/Cargo stable reciente (`tray-icon 0.28` requiere Rust 1.92+ para escritorio; edition2024 mín. 1.85+) y compilador C/C++ (pregunta antes de admin/sudo).
   - Paquetes Linux: `pkg-config libclang-dev libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libgbm-dev libxdo-dev libgtk-3-dev libayatana-appindicator3-dev`.
   - Clona el repo y ejecuta `cargo build --release` (VPS headless: `--no-default-features`).
4. Inicia el daemon (Windows: `.\scripts\start.ps1`, detecta el binario precompilado y `target\release`; macOS/Linux: `<binary> serve --data-dir <dir>` en segundo plano).
5. Haz `cd` al directorio de instalación (`%LOCALAPPDATA%\GeminiOmni`, `~/.local/share/gemini-omni` o el repo clonado), espera a que respondan los puertos 8081, 8767 y 8768 y ejecuta allí `<binary> status --json` y `<binary> doctor --json`.
6. Haz una pausa y guíame para vincular mi cuenta de Google Gemini (`<install_dir>/extension/` o `cdp-login --account main --label "Primary"` en `<install_dir>`). NO leas, imprimas ni envíes `admin-token.txt` ni `secret-token.txt` fuera de mi equipo.
7. Asegúrate de que **Tailscale + Funnel** estén instalados y activos. Para evitar que Tailscale ralentice o secuestre el Wi-Fi/DNS local (sin afectar a Funnel), ejecuta `tailscale set --accept-dns=false`; en Windows, pide permiso antes de usar PowerShell como administrador para subir `InterfaceMetric` del adaptador `Tailscale` a `100` (IPv4 e IPv6) y ejecutar `ipconfig /flushdns`. Activa el **auto-inicio de Windows** (`scripts\install-autostart.ps1 -Enable`, activado por defecto) y confirma el icono de **System Tray** (clic derecho para abrir el panel o salir).
8. Cuando confirme, ejecuta `models sync` en `<install_dir>`, muestra las instrucciones de **Gemini (Add MCP Server)** (`connect gemini`) y pregúntame si quiero conectar clientes IA (`connect claude|cursor|opencode|codex|all --write`) o añadir skills/plugins manuales.
```

**Instalación rápida (precompilado, sin Rust, con Tailscale Funnel y auto-inicio Windows ON):** Windows: `irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex` · macOS/Linux: `curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh` *(requiere un GitHub Release `v*` publicado por `.github/workflows/release.yml`; opciones `GEMINI_OMNI_NO_AUTOSTART=1` o `GEMINI_OMNI_SKIP_TAILSCALE=1`)*.

---

### Instalación manual paso a paso

**¿Cómo abrir la terminal?**
- **Windows:** Pulsa `Win`, escribe `PowerShell` y abre **Windows PowerShell** (o **Terminal**).
- **macOS:** Pulsa `Cmd + Space`, escribe `Terminal` y pulsa `Enter`.
- **Linux:** Abre **Terminal** desde el menú de aplicaciones (o `Ctrl + Alt + T`).

#### Opción A: Descarga manual sin Rust ni compilación (Recomendada)

No necesitas instalar **Git, Rust/Cargo ni C++ Build Tools**:
1. Descarga el archivo para tu sistema en la [última GitHub Release](https://github.com/AdikaRafi/gemini-omni/releases/latest): `gemini-omni-windows-x86_64.zip`, `gemini-omni-macos-aarch64.tar.gz`, `gemini-omni-macos-x86_64.tar.gz`, `gemini-omni-linux-x86_64.tar.gz` o `gemini-omni-linux-x86_64-headless.tar.gz` (~3,3 a 4,3 MB).
2. Extrae el archivo en una carpeta fija (por ejemplo `C:\GeminiOmni` o `~/gemini-omni`).
3. Ejecuta Gemini Omni directamente:
   - **Windows (PowerShell dentro de la carpeta extraída):** `Get-ChildItem -Recurse -File | Unblock-File`, opcional `winget install --id Tailscale.Tailscale -e --source winget` y recomendado `tailscale set --accept-dns=false` (evita lag de DNS sin afectar a Funnel; si hace falta, ejecuta también `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` en PowerShell como **Administrador**), `.\scripts\install-autostart.ps1 -Enable` y luego `.\scripts\start.ps1`.
   - **macOS / Linux:** `chmod +x ./gemini-omni` (macOS: `xattr -d com.apple.quarantine ./gemini-omni 2>/dev/null || true`) y luego `./gemini-omni serve --data-dir .`.
4. Salta los Pasos 1 y 2 (compilación desde código fuente) y pasa directamente a vincular tu cuenta de Google.

#### Opción B: Compilar desde código fuente (Opcional)

#### Paso 1: Instalar las herramientas básicas (Elige tu sistema)

Gemini Omni usa **Rust Edition 2024**, por lo que necesitas **Git**, un **compilador C/C++** y **Rust 1.85 o superior**.

<details open>
<summary><strong>Windows 10 / 11 (Recomendado)</strong></summary>

1. Abre **PowerShell** y ejecuta:
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
   *(Pulsa `Enter` si Rustup te pregunta qué opción usar.)*
2. Instala **Microsoft C++ Build Tools** (necesario para generar archivos `.exe`):
   - Descarga [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), marca **Desktop development with C++** e instala, o ejecuta:
     ```powershell
     winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```
3. **Cierra y vuelve a abrir PowerShell**, luego verifica:
   ```powershell
   git --version
   rustc --version
   cargo --version
   ```
   `rustc --version` debe mostrar `1.85.0` o superior (si es anterior, ejecuta `rustup update stable`).

</details>

<details>
<summary><strong>macOS (Apple Silicon e Intel)</strong></summary>

1. Instala las herramientas de línea de comandos de Xcode:
   ```bash
   xcode-select --install
   ```
2. Instala **Rust**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
3. Verifica `git --version`, `rustc --version` (`>= 1.85.0`) y `cargo --version`.

</details>

<details>
<summary><strong>Linux Escritorio (Ubuntu/Debian, Fedora, Arch)</strong></summary>

1. Instala Git, compilador C, `pkg-config` y cabeceras GTK/X11:
   ```bash
   # Ubuntu / Debian
   sudo apt update && sudo apt install -y git build-essential pkg-config libclang-dev libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libgbm-dev libxdo-dev libgtk-3-dev libayatana-appindicator3-dev
   # Fedora
   sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel
   # Arch Linux
   sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool
   ```
2. Instala **Rust** y verifica `rustc --version` (`>= 1.85.0`):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   git --version && rustc --version && cargo --version
   ```

</details>

<details>
<summary><strong>Linux Headless / VPS (Sin interfaz gráfica)</strong></summary>

1. Instala solo Git y el compilador C (SQLite ya viene incluido):
   ```bash
   sudo apt update && sudo apt install -y git build-essential   # Ubuntu/Debian
   sudo dnf install -y git gcc                                # Fedora
   sudo pacman -S --needed git base-devel                     # Arch
   ```
2. Instala **Rust** (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh && source "$HOME/.cargo/env"`). Usa `--no-default-features` en el Paso 2.

</details>

#### Paso 2: Descargar y compilar Gemini Omni

La primera compilación tarda entre **2 y 5 minutos**. Ver muchas líneas `Compiling ...` es normal.

```powershell
# Windows (PowerShell)
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```
```bash
# macOS / Linux Escritorio
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```
```bash
# Linux Headless / VPS (compilación mínima)
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release --no-default-features
```

#### Paso 3: Iniciar Gemini Omni

```powershell
# Windows (en segundo plano)
.\scripts\start.ps1
.\scripts\start.ps1 -Status   # Verificar estado y RAM
.\scripts\start.ps1 -Stop     # Detener
```
> Si Windows bloquea scripts `.ps1`, usa: `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`

```bash
# macOS / Linux (mantén la terminal abierta; Ctrl+C para detener)
./target/release/gemini-omni serve
```

En el primer inicio se crean estos 4 archivos en tu carpeta `gemini-omni`:

| Archivo | Para qué sirve | ¿Compartir? |
| :--- | :--- | :--- |
| `config.json` | Puertos, enrutamiento, seguridad y túneles | No (local) |
| `omni.db` | Base de datos SQLite local (cuentas, modelos, índice de skills) | **No (privado)** |
| `admin-token.txt` | Clave del panel (`http://127.0.0.1:8768/`) y la extensión | **Nunca compartir** |
| `secret-token.txt` | Clave para que las apps IA usen `:8081` y `:8767` | **Nunca compartir** |

#### Paso 4: Vincular tu cuenta de Google Gemini

**Opción A: Extensión del navegador (más sencilla)**
1. Abre `chrome://extensions`, `brave://extensions` o `edge://extensions`.
2. Activa **Modo desarrollador** (arriba a la derecha).
3. Pulsa **Cargar descomprimida** y elige la carpeta `extension` dentro de `gemini-omni`.
4. Abre [https://gemini.google.com/app](https://gemini.google.com/app) e inicia sesión en Google.
5. Pulsa el icono **Gemini Omni Cookie Sync**, pega el contenido completo de `admin-token.txt` en **Admin Token** y haz clic en **Sync to Gemini Omni**.

**Opción B: Inicio de sesión CLI (sin extensión)**
```powershell
# Windows
.\target\release\gemini-omni.exe cdp-login --account main --label "Primary"
```
```bash
# macOS / Linux
./target/release/gemini-omni cdp-login --account main --label "Primary"
```
Se abrirá una ventana de navegador para iniciar sesión; al terminar, Gemini Omni guarda la sesión y cierra la ventana.

#### Paso 5: Abrir el panel y comprobar

1. Abre [http://127.0.0.1:8768/](http://127.0.0.1:8768/) y pega `admin-token.txt` para entrar.
2. Verifica el estado y sincroniza los modelos (en Windows usa `.\target\release\gemini-omni.exe`):
   ```bash
   ./target/release/gemini-omni status --json
   ./target/release/gemini-omni doctor --json
   ./target/release/gemini-omni models sync
   ```
   Prueba rápida de chat opcional: `./target/release/gemini-omni doctor --live-probe`.

#### Paso 6 (Opcional): Conectar tus apps IA

```bash
./target/release/gemini-omni connect all             # Vista previa segura
./target/release/gemini-omni connect claude --write  # claude | cursor | opencode | codex | all
./target/release/gemini-omni connect claude --remove # Revertir
```

---

### Configuración de MCP en Gemini Omni

Gemini Omni actúa a la vez como **servidor MCP** (`:8767` para clientes IA) y como **hub MCP** (importa servidores MCP externos `stdio` / `http` y plugins dentro de Gemini Omni).

- **Endpoints y autenticación (`:8767`):** `/{token}/mcp` (Streamable HTTP), `/{token}/sse` (SSE, mensajes en `/{token}/messages/`), `/mcp` y `/sse` con `Authorization: Bearer <token>` o `X-Api-Key: <token>`, y `/health`. Por defecto, `?token=` / `?access_token=` solo acepta tokens HMAC TTL `omni1.*` (`server.mcp_allow_legacy_query_master_token: false`).
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ```
- **Cliente MCP genérico (`mcp.json`):**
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
- **Modo de exposición (`server.mcp_exposure_mode`):** Cambia desde el panel (**Plugins & Tools** -> **Tool Policies**) o vía `PUT /api/mcp/exposure-mode` (`x-admin-token`): `compact` (predeterminado: **9 meta-herramientas** `omni_discover_tools`, `omni_call_readonly`, `omni_batch_read`, `omni_call_tool`, `omni_run_pipeline`, `omni_job_start`, `omni_job_status`, `omni_ctx_query`, `omni_skills_router`), `curated` (9 meta-herramientas + hasta 15 herramientas esenciales) o `full` (todas las herramientas permitidas). Añade orígenes de navegador en `server.mcp_allowed_origins`.
- **Añadir servidores MCP externos y plugins (`mcp_servers.json`):** Desde el panel (**Plugins & Tools**: activa **REA**, `rust-anything`, **AGY**, **Claude** o abre **Add or Manage Custom MCP Servers**), por CLI (`plugins list|enable|disable|sync`), API Admin (`GET`/`POST /api/mcp-servers`, `DELETE /api/mcp-servers/{id}`) o editando `mcp_servers.json`:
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
  Las herramientas importadas usan el prefijo `<server_id>__<tool_name>` (en Windows, `npx`/`npm`/`uvx`/`bunx`/`.cmd`/`.bat` se ejecutan automáticamente con `cmd /c`).

---

### Configuración del túnel remoto (Tailscale y Cloudflare)

Expone solo el servidor MCP local (`:8767`) por HTTPS; el panel Admin (`:8768`) permanece limitado a `127.0.0.1`.

1. **Instalar e iniciar sesión en Tailscale:**
   - **Windows:** `winget install -e --id Tailscale.Tailscale` (o `.exe`/`.msi`), e inicia sesión desde el icono de la bandeja (se detecta en `PATH` o `C:\Program Files\Tailscale\tailscale.exe`).
   - **macOS:** Instala la app Standalone/App Store y crea un enlace a la CLI (`sudo ln -s /Applications/Tailscale.app/Contents/MacOS/Tailscale /usr/local/bin/tailscale`), o instala la variante CLI open-source con `brew install --formula tailscale && sudo brew services start tailscale && sudo tailscale up` *(compartir archivos/directorios con Funnel requiere la variante open-source)*.
   - **Linux:** `curl -fsSL https://tailscale.com/install.sh | sh && sudo tailscale up` (opcional sin root: `sudo tailscale set --operator="$USER"`).
2. **Requisitos del tailnet** (`https://login.tailscale.com/admin/`): comprueba que `tailscale status --json` devuelva `"BackendState": "Running"` y un `Self.DNSName` (Funnel requiere v1.38.3+). En **DNS**, activa **MagicDNS** y **HTTPS Certificates** *(los nombres quedan en registros públicos de Certificate Transparency; activar/desactivar repetidamente puede llegar al límite de Let's Encrypt de ~34 h)*. Para `public` (Funnel), entra en **Access controls** -> **Funnel** -> **Add Funnel to policy** (propagación DNS de hasta ~10 min).
   - **Evitar que Tailscale afecte al Wi-Fi / DNS local (recomendado):** En todos los sistemas, ejecuta `tailscale set --accept-dns=false` (Funnel y Serve siguen funcionando con normalidad). En Windows, ejecuta además en PowerShell como **Administrador** `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` para mantener la prioridad de Wi-Fi/Ethernet.
3. **Iniciar el túnel** (tarjeta **MCP Tunnel** del panel, CLI o `POST /api/tunnel/start` con `x-admin-token`):
   ```powershell
   # Windows
   .\scripts\start.ps1 -Tunnel tailscale -Expose private
   .\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443
   ```
   ```bash
   # macOS / Linux (puertos HTTPS permitidos: 443, 8443, 10000)
   ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
   ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
   ./target/release/gemini-omni tunnel status --json
   ./target/release/gemini-omni tunnel stop
   ```
   Claves de `config.json` bajo `"tunnel"`: `mode`, `target_port` (`8767`), `expose` (`private`|`public`), `https_port` (`443`|`8443`|`10000`), `force_overwrite` (`false`), `tunnel_idle_timeout_minutes` (`0`). La URL activa se guarda en `public-url.txt`. No se sobrescriben mappings ajenos sin `force_overwrite` / `--tunnel-force-overwrite` ni se escala un `Serve` privado ajeno a `Funnel` público. En `public`, usa tokens `omni1.*` de vida corta.
4. **Cloudflare Quick Tunnel (URL temporal):** instala `cloudflared` en `PATH` y ejecuta `./target/release/gemini-omni serve --tunnel cloudflare` (Windows: `.\scripts\start.ps1 -Tunnel cloudflare`).

---

### Conectar con Gemini (Add MCP Server)

1. Comprueba que **Tailscale Funnel** esté activo (`http://127.0.0.1:8768/` -> **Dashboard** -> **MCP Tunnel** con `tailscale` + `public (Funnel)`).
2. Abre **Gateway & Connect** -> pestaña **Gemini (Add MCP)**, marca **Show secrets** y copia la URL HTTPS `https://<tu-pc>.ts.net/<token>/mcp` (o haz clic derecho en el icono de **Gemini Omni en la bandeja del sistema de Windows** -> **Salin URL MCP Aktif**).
3. En **Gemini**, abre la configuración de MCP / Extensiones -> **Add MCP Server**, pon el nombre `Gemini Omni`, pega la URL y guarda.
4. Verifica en un chat llamando a `@Gemini Omni` (por ejemplo, para revisar información del sistema o listar archivos del proyecto).

### Añadir Skills y Plugins manualmente

- **Skill (`SKILL.md`):** Crea `<carpeta>/<nombre-skill>/SKILL.md` con frontmatter YAML (`name`, `description`) en `<proyecto>/.agents/skills/`, `~/.gemini/config/skills/`, `~/.agents/skills/` o `~/.claude/skills/`, y pulsa **Sync Skills** en el panel (o `gemini-omni skills sync`).
- **Plugin / Servidor MCP externo:** Usa el formulario en **Plugins & Tools** del panel, edita `mcp_servers.json` (`stdio`/`http`) o crea `~/.gemini/config/plugins/<id>/plugin.json` (con subcarpetas opcionales `skills/` y `rules/`), y actívalo en el panel o con `gemini-omni plugins enable <id> --policy allow`.

---

### Opciones adicionales

<details>
<summary><strong>Multicuenta, Túnel remoto, Inicio automático y Opciones avanzadas</strong></summary>

- **Multicuenta:** Añade otra cuenta con `cdp-login --account backup1 --label "Backup"` o sincronizando otro perfil desde la extensión, y elige `priority_failover`, `round_robin` o `pinned` en el panel.
- **Túnel MCP remoto:** Consulta la sección [Configuración del túnel remoto (Tailscale y Cloudflare)](#configuración-del-túnel-remoto-tailscale-y-cloudflare) arriba.
- **Inicio automático:** En Windows usa `.\scripts\install-autostart.ps1 -Enable` (`-Disable` para quitar). En macOS/Linux usa `launchd` o `systemd --user` apuntando a `gemini-omni serve --data-dir /ruta/a/gemini-omni`.
- **Opciones avanzadas:** Flags de Cargo (`--no-default-features`, `--features telegram`, `--features cdp-browser`), sesiones aisladas (`launch claude|agy`), tokens HMAC (`mcp-token --ttl 30m --scope readonly --json`), skills/plugins (`skills sync`, `plugins list|enable|sync`) y variables de entorno (`OMNI_CDP_BROWSER_BIN`, `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS`, `GEMINI_OMNI_TELEGRAM_TOKEN`, `GEMINI_OMNI_TELEGRAM_CHATS`, `GEMINI_OMNI_LOOPBACK_UPSTREAM`).

</details>

### Solución de problemas

<details>
<summary><strong>Errores comunes y cómo resolverlos</strong></summary>

| Problema | OS | Solución |
| :--- | :--- | :--- |
| `error: feature edition2024 is required` | Todos | Rust es anterior a 1.85. Ejecuta `rustup update stable`. |
| `linker 'link.exe' not found` | Windows | Instala Visual Studio Build Tools (**Desktop development with C++**) y reabre PowerShell. |
| `running scripts is disabled` | Windows | Usa `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1` o `.\target\release\gemini-omni.exe serve`. |
| `HTTP 401 Unauthorized` en `:8081` | Todos | Envía `Authorization: Bearer <secret-token.txt>` o activa `"allow_unauthenticated_localhost": true` en `config.json`. |
| `No Chrome/Brave/Edge binary found` | Todos | Instala un navegador Chromium o define `OMNI_CDP_BROWSER_BIN`. |
| Fallan captura/ratón/teclado | macOS | Concede permisos de **Grabación de pantalla** y **Accesibilidad**. |
| Error en `gtk-sys` / `libappindicator` | Linux | Instala `libgtk-3-dev libayatana-appindicator3-dev` o compila con `--no-default-features --features cdp-browser`. |
| Cookies en VPS Headless | Linux | Reenvía el puerto (`ssh -L 8768:127.0.0.1:8768 user@vps`) y sincroniza localmente con el `admin-token.txt` del VPS. |
| `PortCollision` / puerto ocupado | Todos | Detén instancias previas (`.\scripts\start.ps1 -Stop`) o pasa `--gateway-port`, `--mcp-port`, `--admin-port`. |
| `Tailscale binary not found` | Todos | Instala Tailscale (Windows: `winget install -e --id Tailscale.Tailscale`; Linux: `install.sh`; macOS: symlink a `/usr/local/bin/tailscale` o `brew install --formula tailscale`). |
| `BackendState` / `MagicDNS name is empty` | Todos | Ejecuta `tailscale up` y activa **MagicDNS** + **HTTPS Certificates** en **DNS** de la consola de Tailscale. |
| `Funnel not available` / `ConflictRefused` | Todos | Funnel requiere Tailscale v1.38.3+, atributo `funnel` en **Access controls** y puerto `443`/`8443`/`10000` (~10 min propagación DNS, límite Let's Encrypt ~34 h). Ante conflicto, usa otro puerto o `--tunnel-force-overwrite`. |
| DNS lento o lag en Wi-Fi con Tailscale Funnel activo | Windows / Todos | Ejecuta `tailscale set --accept-dns=false` (no afecta a Funnel). En Windows, ejecuta además `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` en PowerShell como Administrador para que la métrica (`5`) de Tailscale no secuestre el DNS local. |
| `MCP server '...' initialize timed out` / `HTTP 401` | Todos | Prueba el comando `stdio` por separado (timeout 20 s; Windows envuelve `npx`/`npm`/`uvx`/`bunx` con `cmd /c`). `?token=` solo acepta tokens `omni1.*` por defecto. |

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
| `autostart` | Gestiona el auto-inicio de Windows incluyendo Tailscale Funnel (`status`, `enable`, `disable`) |
| `mcp-token` | Emite un token HMAC TTL sin estado (`omni1.*`, `full` o `readonly`, `--ip` opcional) |
| `cdp-login` | Abre una ventana aislada de Chromium vía CDP (`--account <id>`) |
| `connect` | Genera, escribe o elimina configuraciones de cliente (`gemini`, `claude`, `opencode`, `codex`, `cursor` o `all`) |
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

## Agradecimientos

Gemini Omni está inspirado en estos dos proyectos de código abierto:

- [AmajinXLab/gemini-pc-agent](https://github.com/AmajinXLab/gemini-pc-agent)
- [Sophomoresty/gemini-web2api](https://github.com/Sophomoresty/gemini-web2api)

## Licencia

Bajo la [Licencia MIT](LICENSE).
