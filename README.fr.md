<p align="center">
  <img src="assets/readme/hero.svg" alt="Gemini Omni : Démon Rust unifié pour passerelle LLM, serveur MCP PC durci et SPA d'administration" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="Statut CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="Licence MIT"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange?style=flat-square" alt="Rust Edition 2024">
  <img src="https://img.shields.io/badge/version-0.6.1-brightgreen?style=flat-square" alt="Version 0.6.1">
</p>

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.id.md">Bahasa Indonesia</a> |
  <a href="README.de.md">Deutsch</a> |
  <strong>Français</strong> |
  <a href="README.es.md">Español</a>
</p>

**Gemini Omni** est un démon Rust unique à faible empreinte mémoire (`~17 Mo` RSS au repos) réunissant une passerelle Gemini Web2API (`:8081`), un serveur MCP PC durci (`:8767`) avec tunnel Tailscale/Cloudflare, une SPA d'administration locale (`:8768`) et une indexation SQLite FTS5 de fichiers `SKILL.md`.

> **Plateforme & Conditions d'utilisation :** Gemini Omni est conçu **Windows-first** (`win32job`, `uiautomation`, scripts PowerShell). La passerelle Web2API utilise les cookies de session du navigateur ; utilisez-la de manière responsable et à vos propres risques vis-à-vis des conditions d'utilisation du service.

## Démarrage rapide

Nécessite la chaîne d'outils Rust (`cargo`) sous Windows :

```powershell
cargo build --release
.\scripts\start.ps1
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json
```

Ouvrez le tableau de bord local sur `http://127.0.0.1:8768/` et connectez-vous avec le jeton présent dans `admin-token.txt`.

## Services & Ports

| Service | Adresse | Rôle |
| :--- | :--- | :--- |
| **Passerelle LLM** | `http://127.0.0.1:8081` | Endpoints compatibles OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`) et Google (`/v1beta/models`) avec pool multi-comptes et bascule 429/401. |
| **Serveur MCP PC** | `http://127.0.0.1:8767` | Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`) et `/health` minimal pour les outils PC et plugins externes. |
| **SPA Admin & Agent** | `http://127.0.0.1:8768` | Interface web locale pour le routage, les quotas, les plugins, les skills, le contrôle d'accès, les approbations et les instantanés d'annulation. |

## Utilisation de la passerelle API (`:8081`)

Depuis la `v0.6.1`, `:8081` est **fail-closed par défaut** : lorsque `gateway.api_keys` est vide, les clients doivent fournir le jeton de `secret-token.txt` (ou activer explicitement `gateway.allow_unauthenticated_localhost = true` dans `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Bonjour"}]}'
```

## Licence

Distribué sous [licence MIT](LICENSE).
