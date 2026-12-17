<p align="center">
  <img src="assets/readme/hero.svg" alt="Gemini Omni: Demonio Rust unificado para Gateway LLM, Servidor MCP PC endurecido y Admin SPA" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="Estado CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange?style=flat-square" alt="Rust Edition 2024">
  <img src="https://img.shields.io/badge/version-0.6.1-brightgreen?style=flat-square" alt="Versión 0.6.1">
</p>

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.id.md">Bahasa Indonesia</a> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.fr.md">Français</a> |
  <strong>Español</strong>
</p>

**Gemini Omni** es un demonio Rust único de bajo consumo de memoria (`~17 MB` RSS en reposo) que combina un Gateway Gemini Web2API (`:8081`), un servidor MCP para PC endurecido (`:8767`) con túneles Tailscale/Cloudflare, una SPA de administración local (`:8768`) y búsqueda SQLite FTS5 de archivos `SKILL.md`.

> **Aviso de plataforma y términos:** Gemini Omni está diseñado **Windows-first** (`win32job`, `uiautomation`, scripts PowerShell). El gateway Web2API utiliza cookies de sesión del navegador; úsalo de forma responsable y bajo tu propio riesgo respecto a los Términos de Servicio.

## Inicio rápido

Requiere la cadena de herramientas de Rust (`cargo`) en Windows:

```powershell
cargo build --release
.\scripts\start.ps1
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json
```

Abre el panel local en `http://127.0.0.1:8768/` e inicia sesión con el token de `admin-token.txt`.

## Servicios y Puertos

| Servicio | Dirección | Propósito |
| :--- | :--- | :--- |
| **LLM Gateway** | `http://127.0.0.1:8081` | Endpoints compatibles con OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`) y Google (`/v1beta/models`) con pool multi-cuenta y conmutación 429/401. |
| **PC MCP Server** | `http://127.0.0.1:8767` | Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`) y `/health` mínimo para herramientas locales y plugins MCP externos. |
| **Admin SPA & Agente** | `http://127.0.0.1:8768` | Panel web local para enrutamiento, límites de uso, plugins, skills, control de acceso, aprobaciones y snapshots de deshacer. |

## Uso del API Gateway (`:8081`)

Desde `v0.6.1`, `:8081` es **fail-closed por defecto**: si `gateway.api_keys` está vacío, los clientes deben enviar el token de `secret-token.txt` (o activar explícitamente `gateway.allow_unauthenticated_localhost = true` en `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Hola"}]}'
```

## Licencia

Distribuido bajo la [Licencia MIT](LICENSE).
