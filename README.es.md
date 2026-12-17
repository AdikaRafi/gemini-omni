<p align="center">
  <img src="assets/readme/hero.svg" alt="Gemini Omni: demonio unificado en Rust para pasarela LLM, servidor MCP de PC reforzado y SPA de administración" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="Estado de CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange?style=flat-square" alt="Rust Edition 2024">
  <img src="https://img.shields.io/badge/version-0.6.1-brightgreen?style=flat-square" alt="Versión 0.6.1">
  <img src="https://img.shields.io/badge/platform-windows--first-0078D4?style=flat-square" alt="Windows-first">
</p>

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.id.md">Bahasa Indonesia</a> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.fr.md">Français</a> |
  <strong>Español</strong>
</p>

**Gemini Omni** es un único demonio Rust de bajo consumo de RAM (`~17 MB` RSS en reposo) que combina una pasarela Gemini Web2API multicuenta (`:8081`), un servidor MCP de PC reforzado (`:8767`) con túneles Tailscale/Cloudflare, una SPA de administración offline-first (`:8768`) y búsqueda SQLite FTS5 de archivos `SKILL.md`.

> **Aviso de plataforma y términos:** Gemini Omni está orientado **prioritariamente a Windows** (`win32job`, `uiautomation`, scripts de ciclo de vida en PowerShell). La pasarela Web2API utiliza cookies de sesión del navegador; úsala con responsabilidad y bajo tu propio riesgo respecto a los Términos de Servicio del proveedor.

## Vista previa del panel

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Panel SPA de administración local de Gemini Omni (datos de demostración depurados)" width="100%">
</p>

<sub>Renderizado sin conexión con telemetría de demostración depurada en modo oscuro — tarjetas del grupo multicuenta, gráfico de tráfico de 24 h, KPIs de RAM/CPU/skills en vivo y estado del túnel.</sub>

## Aspectos destacados

- **68 herramientas locales de PC integradas** en 14 categorías (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` y `Skills`).
- **Agrupación multicuenta y failover** con etiquetas de nivel, enrutamiento por prioridad, recuperación de cooldown 429/401, límites suaves por hora/día y sincronización de cookies del navegador en 1 clic.
- **Hub de plugins MCP externos** con descubrimiento progresivo de `SKILL.md` respaldado por SQLite FTS5 (`porter unicode61` + `trigram`).
- **Seguridad fail-closed por defecto** en `v0.6.1`: tokens TTL HMAC con alcance (`omni1.*`), extracción del `X-Forwarded-For` más a la derecha, protección de rutas del sistema y secretos, cola de aprobaciones, instantáneas de deshacer y redacción en vivo con `SecretScrubber`.

## Inicio rápido

Requiere el toolchain de Rust (`cargo`) en Windows.

```powershell
# 1. Compilar el binario de release
cargo build --release

# 2. Iniciar el demonio en segundo plano (solo local)
.\scripts\start.ps1

# O exponer MCP públicamente mediante Tailscale Funnel (:8443)
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Comprobar estado, uso de RAM y diagnósticos
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json
```

Abre `http://127.0.0.1:8768/` e inicia sesión con el token de `admin-token.txt` (generado automáticamente en el primer arranque).

## Servicios y puertos

| Servicio | Dirección | Propósito |
| :--- | :--- | :--- |
| **Pasarela LLM** | `http://127.0.0.1:8081` | Endpoints compatibles con OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`) y Google (`/v1beta/models`) con pool multicuenta, failover 429/401 y hasta 6 imágenes adjuntas por solicitud. |
| **Servidor MCP PC** | `http://127.0.0.1:8767` | Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`) y `/health` mínimo para herramientas locales de PC y plugins MCP externos. |
| **SPA Admin y Agente** | `http://127.0.0.1:8768` | Panel exclusivo en localhost para enrutamiento de cuentas, límites de uso, plugins, skills, alcance de acceso, aprobaciones, instantáneas de deshacer y chat con agente local. |

## Arquitectura

<p align="center">
  <img src="assets/readme/architecture.svg" alt="Arquitectura del workspace de 7 crates de Gemini Omni" width="100%">
</p>

El workspace está dividido en 7 crates: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills` y `omni-tools`.

## Comandos CLI

| Comando | Resumen |
| :--- | :--- |
| `serve` | Inicia el demonio unificado de Pasarela (`:8081`), MCP (`:8767`) y Admin (`:8768`) |
| `doctor` / `status` | Verifica la disponibilidad del entorno, SQLite FTS5, raíces de skills y versión |
| `skills` / `plugins` | Consulta skills de agente indexados y gestiona plugins MCP externos |
| `models` | Inspecciona o sincroniza modelos dinámicos de Gemini Web por cuenta |
| `tunnel` | Inspecciona o detiene el túnel MCP de Tailscale / Cloudflare |
| `mcp-token` | Emite un token TTL HMAC sin estado de corta duración (`omni1.*`) para MCP |
| `cdp-login` | Abre una ventana puntual de Chromium para guardar cookies mediante CDP |
| `connect` | Genera, escribe o elimina configuraciones de clientes (`claude`, `opencode`, `codex`, `cursor`) |
| `launch` / `relay` | Ejecuta sesiones aisladas de Claude Code / Antigravity o instala agentes relay por nivel |

## Uso de la pasarela API (`:8081`)

A partir de `v0.6.1`, `:8081` opera en modo **fail-closed por defecto**: cuando `gateway.api_keys` está vacío, los clientes deben enviar el token de `secret-token.txt` (o habilitar explícitamente `gateway.allow_unauthenticated_localhost = true` en `config.json`).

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

1. Abre `chrome://extensions` (o `brave://extensions`) y activa el **Modo de desarrollador**.
2. Haz clic en **Cargar descomprimida** y selecciona la carpeta `extension/`.
3. Inicia sesión en `https://gemini.google.com/app`, abre **Gemini Omni Cookie Sync**, pega `admin-token.txt` y pulsa **1-Click Push to Gemini Omni**.

## Seguridad y mantenimiento

- **MCP Zero-Trust:** Tokens TTL HMAC-SHA256 con alcance (`omni1.*`, `readonly` o `full`, vinculación IP opcional), extracción del `X-Forwarded-For` más a la derecha en proxies loopback, CORS Host/Origin estricto y `Fail2BanStore`.
- **Autenticación fail-closed y rotación atómica:** TOTP de administrador rechaza el inicio de sesión (`503`) si el secreto falta o está vacío; la rotación de emergencia reescribe los tokens de forma atómica y actualiza `SecretScrubber` en vivo.
- **Protecciones de ejecución:** Los directorios del sistema operativo y archivos secretos están bloqueados; las herramientas destructivas requieren aprobación y generan instantáneas de deshacer; `SecretScrubber` oculta tokens en logs y salidas.
- **Higiene de almacenamiento:** SQLite funciona en modo WAL con `PRAGMA auto_vacuum = INCREMENTAL`. Ejecuta compactación y recuperación completa bajo demanda:

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

## Licencia

Distribuido bajo la [Licencia MIT](LICENSE).
