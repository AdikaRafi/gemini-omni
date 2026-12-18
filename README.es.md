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

**Gemini Omni** se compila en un único demonio Rust que reúne una pasarela Gemini Web2API multicuenta (`:8081`), un servidor MCP local de PC (`:8767`) con túnel opcional por Tailscale o Cloudflare, una SPA de administración integrada en el binario mediante `rust-embed` (`:8768`) y búsqueda de `SKILL.md` con SQLite FTS5.

> **Aviso de plataforma y términos:** Gemini Omni prioriza **Windows** (`win32job`, `uiautomation`, scripts PowerShell). La pasarela Web2API envía solicitudes con cookies de sesión del navegador; úsala con responsabilidad y bajo tu propio riesgo respecto a los Términos de Servicio del proveedor.

## Vista previa del panel

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Panel Admin SPA local de Gemini Omni (datos de demostración depurados)" width="100%">
</p>

<sub>Captura estática renderizada con telemetría de demostración depurada en modo oscuro: tarjetas del pool multicuenta, tráfico de 24h, KPI de RAM/CPU/habilidades y estado del túnel.</sub>

## Capacidades

- **68 herramientas locales de PC integradas** en 14 categorías (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` y `Skills`).
- **Pool multicuenta y conmutación por error** con etiquetas de nivel, enrutamiento por prioridad, recuperación de cooldown 429/401, límites suaves por hora/día y sincronización de cookies mediante extensión del navegador.
- **Centro de plugins MCP externos** con descubrimiento progresivo de `SKILL.md` respaldado por SQLite FTS5 (`porter unicode61` y `trigram`).
- **Configuración fail-closed por defecto en `v0.6.1`:** tokens HMAC TTL con alcance limitado (`omni1.*`), lectura del salto `X-Forwarded-For` más a la derecha tras proxies loopback, bloqueo de rutas del sistema/secretos, cola de aprobación, instantáneas de reversión y censura mediante `SecretScrubber`.

## Inicio rápido

Requiere la toolchain de Rust (`cargo`) en Windows.

```powershell
# 1. Compilar el binario de release
cargo build --release

# 2. Iniciar el demonio en segundo plano (solo local)
.\scripts\start.ps1

# O exponer MCP públicamente mediante Tailscale Funnel (:8443)
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Comprobar estado, RSS del proceso y diagnósticos
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json

# 4. Detener el demonio
.\scripts\start.ps1 -Stop
```

Por defecto, `.\scripts\start.ps1` usa la raíz del repositorio como directorio de datos (cámbialo con `-DataDir`). Abre `http://127.0.0.1:8768/` e inicia sesión con el token de `admin-token.txt` (generado en el primer arranque junto con `secret-token.txt` en el directorio de datos).

## Servicios y puertos

| Marca | Servicio | Dirección | Función |
| :---: | :--- | :--- | :--- |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo general de Gemini Omni"> | **Pasarela LLM** | `http://127.0.0.1:8081` | Endpoints OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`, `/v1/messages/count_tokens`), Google (`/v1beta/models`) y `/v1/agent/run` con pool multicuenta, failover 429/401 y hasta 6 imágenes adjuntas por solicitud. |
| <img src="assets/brand/mcp-logo.svg" width="28" height="28" alt="Logo del servidor MCP de Gemini Omni"> | **Servidor MCP de PC** | `http://127.0.0.1:8767` | Streamable HTTP (`/mcp`, `/{token}/mcp`), SSE (`/sse`, `/{token}/sse`), icono de metadatos (`/logo.png`) y `/health` mínimo sin autenticación para herramientas locales de PC y plugins MCP externos. |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo de Admin SPA de Gemini Omni"> | **Admin SPA y agente** | `http://127.0.0.1:8768` | Panel exclusivo para localhost (recursos integrados en el binario vía `rust-embed`) para enrutamiento, límites, plugins, habilidades, alcance de acceso, aprobaciones, instantáneas de reversión y chat del agente local. |
| <img src="assets/brand/extension-logo.svg" width="28" height="28" alt="Logo de la extensión Cookie Sync de Gemini Omni"> | **Extensión Cookie Sync** | `extension/` (MV3) | Extensión Chromium (`v3.0.0`) que sincroniza cookies multicuenta de Google, tokens XSRF y niveles de modelos Gemini directamente a `127.0.0.1:8768`. |

## Arquitectura

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/architecture-light.svg">
    <img src="assets/readme/architecture-light.svg" alt="Arquitectura del workspace de 7 crates de Gemini Omni" width="100%">
  </picture>
</p>

El workspace incluye 7 crates: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills` y `omni-tools`.

## Comandos CLI

| Comando | Resumen |
| :--- | :--- |
| `serve` | Inicia la pasarela (`:8081`), MCP (`:8767`) y Admin (`:8768`) en un solo demonio |
| `doctor` | Verifica disponibilidad del entorno, SQLite FTS5 y raíces locales de habilidades AGY (`--json`, `--live-probe`) |
| `status` | Muestra la disponibilidad y versión del demonio (`--json`) |
| `skills` | Sincroniza y consulta habilidades AGY / Open Agent indexadas en SQLite FTS5 |
| `plugins` | Descubre, activa, desactiva y sincroniza plugins externos (REA, rust-anything, AGY, Claude) |
| `models` | Inspecciona o sincroniza modelos de Gemini Web por cuenta en `omni.db` |
| `tunnel` | Inspecciona o detiene el túnel MCP de Tailscale o Cloudflare |
| `mcp-token` | Emite un token HMAC TTL sin estado (`omni1.*`, `full` o `readonly`, `--ip` opcional) |
| `cdp-login` | Abre una ventana aislada de Chromium mediante CDP (`--account <id>`) |
| `connect` | Genera, escribe o elimina configuraciones de cliente (`claude`, `opencode`, `codex`, `cursor` o `all`) |
| `launch` | Inicia `claude` o `agy` en un entorno aislado de Gemini Omni sin tocar la configuración global (`--dry-run` disponible) |
| `relay` | Instala archivos de relevo para subagentes según nivel en `antigravity` o `claude` |

## Uso de la pasarela API (`:8081`)

Desde `v0.6.1`, `:8081` opera en modo **fail-closed por defecto**: si `gateway.api_keys` está vacío, `gateway.allow_unauthenticated_localhost` permanece en `false`, por lo que los clientes deben enviar el token de `secret-token.txt` (o configurar explícitamente `gateway.allow_unauthenticated_localhost = true` en `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Hola"}]}'
```

<details>
<summary>Ejemplos con OpenAI Python SDK y Google Gemini CLI</summary>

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

Para clientes compatibles con Gemini, apunta la URL base a `http://127.0.0.1:8081` y llama a `/v1beta/models/{model}:generateContent` con la cabecera `x-goog-api-key`.

</details>

## Multicuenta y sincronización de cookies (`extension/`)

1. Abre `chrome://extensions` (o `brave://extensions`) y activa **Developer mode**.
2. Haz clic en **Load unpacked** y selecciona la carpeta `extension/`.
3. Inicia sesión en `https://gemini.google.com/app`, abre la ventana emergente **Gemini Omni Sync**, pega el token de `admin-token.txt` y haz clic en **Sync to Gemini Omni**.

## Seguridad y mantenimiento

- **Control de acceso MCP:** Tokens HMAC-SHA256 TTL con alcance limitado (`omni1.*`, `readonly` o `full`, enlace de IP opcional), lectura del salto `X-Forwarded-For` válido más a la derecha solo cuando el par TCP directo es loopback (`127.0.0.1` o `::1`), validación estricta de `Origin` CORS y `Fail2BanStore`.
- **Autenticación fail-closed y rotación atómica:** Admin TOTP rechaza el acceso con HTTP `503` si está activo y `admin-totp.txt` falta o está vacío. La rotación de emergencia reescribe los tokens de forma atómica y actualiza `SecretScrubber`.
- **Control de rutas y herramientas:** Los directorios protegidos del sistema y archivos secretos (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`) están bloqueados. Las herramientas destructivas exigen aprobación y crean instantáneas de reversión; `SecretScrubber` oculta tokens en registros y salidas.
- **Mantenimiento de SQLite:** `omni.db` se ejecuta en modo WAL con `PRAGMA auto_vacuum = INCREMENTAL`. Ejecuta la compactación y recuperación completa de la freelist bajo demanda:

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

<details>
<summary>Recursos de marca e identidad visual (<code>assets/brand/</code>)</summary>

Todos los iconos y banners siguen el sistema de diseño del repositorio ([`design.md`](design.md) y [`assets/brand/DESIGN_PHILOSOPHY.md`](assets/brand/DESIGN_PHILOSOPHY.md)): Obsidian (`#13161D`), Warm Paper (`#F4F5F7`), Terracotta (`#C2410C` / `#EA580C`), Teal (`#0F766E` / `#14B8A6`) y Amber (`#B45309` / `#F59E0B`).

| Recurso | Fuente y exportación | Destinos sincronizados |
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
