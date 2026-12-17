<p align="center">
  <img src="assets/readme/hero.svg" alt="Gemini Omni : démon Rust unifié pour passerelle LLM, serveur MCP PC durci et SPA d'administration" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="Statut CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="Licence MIT"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange?style=flat-square" alt="Rust Edition 2024">
  <img src="https://img.shields.io/badge/version-0.6.1-brightgreen?style=flat-square" alt="Version 0.6.1">
  <img src="https://img.shields.io/badge/platform-windows--first-0078D4?style=flat-square" alt="Windows-first">
</p>

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.id.md">Bahasa Indonesia</a> |
  <a href="README.de.md">Deutsch</a> |
  <strong>Français</strong> |
  <a href="README.es.md">Español</a>
</p>

**Gemini Omni** est un démon Rust unique et léger en RAM (`~17 MB` RSS au repos) réunissant une passerelle Gemini Web2API multi-comptes (`:8081`), un serveur MCP PC durci (`:8767`) avec tunnel Tailscale/Cloudflare, une SPA d'administration offline-first (`:8768`) et la recherche SQLite FTS5 de fichiers `SKILL.md`.

> **Avis plateforme et conditions :** Gemini Omni est conçu **d'abord pour Windows** (`win32job`, `uiautomation`, scripts PowerShell). La passerelle Web2API s'appuie sur des cookies de session navigateur ; utilisez-la de manière responsable et à vos propres risques vis-à-vis des conditions d'utilisation du service en amont.

## Aperçu du tableau de bord

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Tableau de bord SPA d'administration local de Gemini Omni (données de démonstration assainies)" width="100%">
</p>

<sub>Rendu hors ligne avec des données de démonstration assainies en mode sombre — cartes du pool multi-comptes, graphique de trafic sur 24 h, indicateurs RAM/CPU/skills en direct et statut du tunnel.</sub>

## Points forts

- **68 outils PC locaux intégrés** répartis en 14 catégories (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` et `Skills`).
- **Mutualisation multi-comptes et basculement** avec étiquettes de niveau, routage par priorité, reprise après cooldown 429/401, limites douces horaires/journalières et synchronisation des cookies navigateur en 1 clic.
- **Hub de plugins MCP externes** avec découverte progressive de `SKILL.md` appuyée sur SQLite FTS5 (`porter unicode61` + `trigram`).
- **Sécurité fail-closed par défaut** dans `v0.6.1` : jetons TTL HMAC à portée limitée (`omni1.*`), extraction du `X-Forwarded-For` le plus à droite, protection des répertoires système et secrets, file d'approbation, instantanés d'annulation et masquage en direct via `SecretScrubber`.

## Démarrage rapide

Nécessite la chaîne d'outils Rust (`cargo`) sous Windows.

```powershell
# 1. Compiler le binaire release
cargo build --release

# 2. Démarrer le démon en arrière-plan (local uniquement)
.\scripts\start.ps1

# Ou exposer MCP publiquement via Tailscale Funnel (:8443)
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Vérifier le statut, la RAM et le diagnostic
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json
```

Ouvrez `http://127.0.0.1:8768/` et connectez-vous avec le jeton contenu dans `admin-token.txt` (généré automatiquement au premier lancement).

## Services et ports

| Service | Adresse | Rôle |
| :--- | :--- | :--- |
| **Passerelle LLM** | `http://127.0.0.1:8081` | Endpoints compatibles OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`) et Google (`/v1beta/models`) avec pool multi-comptes, basculement 429/401 et jusqu'à 6 images jointes par requête. |
| **Serveur MCP PC** | `http://127.0.0.1:8767` | Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`) et `/health` minimal pour les outils PC locaux et plugins MCP externes. |
| **SPA Admin & Agent** | `http://127.0.0.1:8768` | Tableau de bord limité à localhost pour le routage des comptes, limites d'usage, plugins, skills, périmètre d'accès, approbations, instantanés d'annulation et chat d'agent local. |

## Architecture

<p align="center">
  <img src="assets/readme/architecture.svg" alt="Architecture workspace 7 crates de Gemini Omni" width="100%">
</p>

Le workspace est organisé en 7 crates : `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills` et `omni-tools`.

## Commandes CLI

| Commande | Résumé |
| :--- | :--- |
| `serve` | Démarre le démon unifié Passerelle (`:8081`), MCP (`:8767`) et Admin (`:8768`) |
| `doctor` / `status` | Vérifie la disponibilité du runtime, SQLite FTS5, les racines de skills et la version |
| `skills` / `plugins` | Interroge les skills d'agents indexés et gère les plugins MCP externes |
| `models` | Inspecte ou synchronise les modèles Gemini Web dynamiques par compte |
| `tunnel` | Inspecte ou arrête le tunnel MCP Tailscale / Cloudflare |
| `mcp-token` | Génère un jeton TTL HMAC sans état à courte durée de vie (`omni1.*`) |
| `cdp-login` | Ouvre une fenêtre de connexion Chromium ponctuelle pour enregistrer les cookies via CDP |
| `connect` | Génère, écrit ou supprime les configurations client (`claude`, `opencode`, `codex`, `cursor`) |
| `launch` / `relay` | Lance des sessions Claude Code / Antigravity isolées ou installe les agents relais par niveau |

## Utilisation de la passerelle API (`:8081`)

Depuis `v0.6.1`, `:8081` est **fail-closed par défaut** : lorsque `gateway.api_keys` est vide, les clients doivent transmettre le jeton de `secret-token.txt` (ou définir explicitement `gateway.allow_unauthenticated_localhost = true` dans `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Bonjour"}]}'
```

<details>
<summary>Exemples SDK Python OpenAI et Google Gemini CLI</summary>

```python
from pathlib import Path
from openai import OpenAI

api_key = Path("secret-token.txt").read_text().strip()
client = OpenAI(base_url="http://127.0.0.1:8081/v1", api_key=api_key)
resp = client.chat.completions.create(
    model="gemini-4-neon@think=medium",
    messages=[{"role": "user", "content": "Résume l'espace de travail actuel."}],
)
print(resp.choices[0].message.content)
```

Pour les clients de type Gemini, pointez l'URL de base sur `http://127.0.0.1:8081` et appelez `/v1beta/models/{model}:generateContent` avec l'en-tête `x-goog-api-key`.

</details>

## Multi-comptes et synchronisation des cookies (`extension/`)

1. Ouvrez `chrome://extensions` (ou `brave://extensions`) et activez le **mode développeur**.
2. Cliquez sur **Charger l'extension non empaquetée** et sélectionnez le dossier `extension/`.
3. Connectez-vous à `https://gemini.google.com/app`, ouvrez **Gemini Omni Cookie Sync**, collez `admin-token.txt` puis cliquez sur **1-Click Push to Gemini Omni**.

## Sécurité et maintenance

- **MCP Zero-Trust :** Jetons TTL HMAC-SHA256 à portée limitée (`omni1.*`, `readonly` ou `full`, liaison IP optionnelle), extraction du `X-Forwarded-For` le plus à droite derrière proxy loopback, CORS Host/Origin strict et `Fail2BanStore`.
- **Authentification fail-closed et rotation atomique :** Le TOTP admin refuse la connexion (`503`) si le secret est absent ou vide ; la rotation d'urgence réécrit les jetons de façon atomique et recharge `SecretScrubber` à chaud.
- **Garde-fous d'exécution :** Les répertoires système OS et fichiers secrets sont bloqués ; les outils destructeurs exigent une approbation et créent un instantané d'annulation ; `SecretScrubber` masque les jetons dans les journaux et sorties.
- **Hygiène de stockage :** SQLite fonctionne en mode WAL avec `PRAGMA auto_vacuum = INCREMENTAL`. Lancez la compaction et la récupération complète à la demande :

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

## Licence

Distribué sous [Licence MIT](LICENSE).
