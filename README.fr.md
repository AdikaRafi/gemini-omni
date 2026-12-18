<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/hero-light.svg">
    <img src="assets/readme/hero-light.svg" alt="Gemini Omni : démon Rust pour passerelle Gemini Web2API, serveur MCP PC local et Admin SPA" width="100%">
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
  <strong>Français</strong> |
  <a href="README.es.md">Español</a>
</p>

# Gemini Omni

**Gemini Omni** se compile en un seul démon Rust réunissant une passerelle Gemini Web2API multi-comptes (`:8081`), un serveur MCP PC local (`:8767`) avec tunnel Tailscale ou Cloudflare en option, une SPA d'administration intégrée au binaire via `rust-embed` (`:8768`) et la recherche `SKILL.md` sous SQLite FTS5.

> **Plateforme et conditions d'utilisation :** Gemini Omni cible d'abord **Windows** (`win32job`, `uiautomation`, scripts PowerShell). La passerelle Web2API s'appuie sur les cookies de session du navigateur : utilisez-la de manière responsable et à vos propres risques vis-à-vis des conditions d'utilisation en amont.

## Aperçu du tableau de bord

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Interface Admin SPA locale de Gemini Omni (données de démo nettoyées)" width="100%">
</p>

<sub>Capture statique générée à partir de télémétrie de démo nettoyée en mode sombre : cartes du pool multi-comptes, trafic 24h, KPI RAM/CPU/compétences et statut du tunnel.</sub>

## Fonctionnalités

- **68 outils PC locaux intégrés** répartis en 14 catégories (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` et `Skills`).
- **Pool multi-comptes et bascule** avec libellés de niveau, routage par priorité, récupération de cooldown 429/401, limites souples horaires/quotidiennes et synchronisation des cookies via extension navigateur.
- **Hub de plugins MCP externes** avec découverte progressive de `SKILL.md` adossée à SQLite FTS5 (`porter unicode61` et `trigram`).
- **Paramètres fail-closed par défaut dans `v0.6.1` :** jetons HMAC TTL à portée limitée (`omni1.*`), lecture du saut `X-Forwarded-For` le plus à droite derrière un proxy loopback, blocage des chemins OS/secrets, file d'approbation, instantanés d'annulation et masquage par `SecretScrubber`.

## Démarrage rapide

Nécessite la chaîne d'outils Rust (`cargo`) sous Windows.

```powershell
# 1. Compiler le binaire release
cargo build --release

# 2. Démarrer le démon en arrière-plan (local uniquement)
.\scripts\start.ps1

# Ou exposer MCP publiquement via Tailscale Funnel (:8443)
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Vérifier le statut, le RSS du processus et le diagnostic
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json

# 4. Arrêter le démon
.\scripts\start.ps1 -Stop
```

Par défaut, `.\scripts\start.ps1` utilise la racine du dépôt comme répertoire de données (modifiable via `-DataDir`). Ouvrez `http://127.0.0.1:8768/` et connectez-vous avec le jeton présent dans `admin-token.txt` (généré au premier lancement avec `secret-token.txt` dans le répertoire de données).

## Services et ports

| Icône | Service | Adresse | Rôle |
| :---: | :--- | :--- | :--- |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo général Gemini Omni"> | **Passerelle LLM** | `http://127.0.0.1:8081` | Points de terminaison OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`, `/v1/messages/count_tokens`), Google (`/v1beta/models`) et `/v1/agent/run` avec pool multi-comptes, bascule 429/401 et jusqu'à 6 images par requête. |
| <img src="assets/brand/mcp-logo.svg" width="28" height="28" alt="Logo du serveur MCP Gemini Omni"> | **Serveur MCP PC** | `http://127.0.0.1:8767` | Streamable HTTP (`/mcp`, `/{token}/mcp`), SSE (`/sse`, `/{token}/sse`), icône exposée (`/logo.png`) et `/health` minimal sans authentification pour les outils PC locaux et les plugins MCP externes. |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo Admin SPA Gemini Omni"> | **Admin SPA et agent** | `http://127.0.0.1:8768` | Tableau de bord localhost uniquement (ressources intégrées via `rust-embed`) pour le routage, les quotas, plugins, compétences, périmètre d'accès, approbations, instantanés d'annulation et chat d'agent local. |
| <img src="assets/brand/extension-logo.svg" width="28" height="28" alt="Logo de l'extension Cookie Sync Gemini Omni"> | **Extension Cookie Sync** | `extension/` (MV3) | Extension Chromium (`v3.0.0`) qui synchronise les cookies Google multi-comptes, les jetons XSRF et les niveaux de modèles Gemini vers `127.0.0.1:8768`. |

## Architecture

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/architecture-light.svg">
    <img src="assets/readme/architecture-light.svg" alt="Architecture du workspace 7 crates de Gemini Omni" width="100%">
  </picture>
</p>

Le workspace regroupe 7 crates : `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills` et `omni-tools`.

## Commandes CLI

| Commande | Résumé |
| :--- | :--- |
| `serve` | Démarre la passerelle (`:8081`), MCP (`:8767`) et Admin (`:8768`) dans un seul démon |
| `doctor` | Vérifie la disponibilité runtime, SQLite FTS5 et les dossiers de compétences AGY locaux (`--json`, `--live-probe`) |
| `status` | Affiche l'état et la version du démon (`--json`) |
| `skills` | Synchronise et interroge les compétences AGY / Open Agent indexées dans SQLite FTS5 |
| `plugins` | Détecte, active, désactive et synchronise les plugins externes (REA, rust-anything, AGY, Claude) |
| `models` | Inspecte ou synchronise les modèles Gemini Web par compte dans `omni.db` |
| `tunnel` | Inspecte ou arrête le tunnel MCP Tailscale ou Cloudflare |
| `mcp-token` | Génère un jeton HMAC TTL sans état (`omni1.*`, `full` ou `readonly`, `--ip` en option) |
| `cdp-login` | Ouvre une fenêtre Chromium isolée via CDP (`--account <id>`) |
| `connect` | Génère, écrit ou supprime les configurations clientes (`claude`, `opencode`, `codex`, `cursor` ou `all`) |
| `launch` | Lance `claude` ou `agy` dans un environnement Gemini Omni isolé sans modifier les réglages globaux (`--dry-run` disponible) |
| `relay` | Installe les fichiers relais de sous-agents sensibles aux niveaux pour `antigravity` ou `claude` |

## Utilisation de la passerelle API (`:8081`)

Depuis `v0.6.1`, `:8081` est **fail-closed par défaut** : quand `gateway.api_keys` est vide, `gateway.allow_unauthenticated_localhost` reste à `false`, et les clients doivent envoyer le jeton de `secret-token.txt` (ou définir explicitement `gateway.allow_unauthenticated_localhost = true` dans `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Bonjour"}]}'
```

<details>
<summary>Exemples OpenAI Python SDK et Google Gemini CLI</summary>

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

Pour les clients compatibles Gemini, définissez l'URL de base sur `http://127.0.0.1:8081` et appelez `/v1beta/models/{model}:generateContent` avec l'en-tête `x-goog-api-key`.

</details>

## Multi-comptes et synchronisation des cookies (`extension/`)

1. Ouvrez `chrome://extensions` (ou `brave://extensions`) et activez **Developer mode**.
2. Cliquez sur **Load unpacked** et sélectionnez le dossier `extension/`.
3. Connectez-vous à `https://gemini.google.com/app`, ouvrez le popup **Gemini Omni Sync**, collez le jeton de `admin-token.txt`, puis cliquez sur **Sync to Gemini Omni**.

## Sécurité et maintenance

- **Contrôle d'accès MCP :** Jetons HMAC-SHA256 TTL à portée limitée (`omni1.*`, `readonly` ou `full`, liaison IP optionnelle), lecture du saut `X-Forwarded-For` valide le plus à droite uniquement lorsque le pair TCP direct est loopback (`127.0.0.1` ou `::1`), contrôle CORS `Origin` strict et `Fail2BanStore`.
- **Authentification fail-closed et rotation atomique :** Le TOTP d'administration renvoie HTTP `503` s'il est activé avec un fichier `admin-totp.txt` manquant ou vide. La rotation d'urgence réécrit les jetons de façon atomique et actualise `SecretScrubber`.
- **Contrôle des chemins et des outils :** Les répertoires OS protégés et fichiers secrets (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`) sont bloqués. Les outils destructeurs demandent une approbation et créent des instantanés d'annulation ; `SecretScrubber` masque les jetons dans les journaux et sorties d'outils.
- **Maintenance SQLite :** `omni.db` fonctionne en mode WAL avec `PRAGMA auto_vacuum = INCREMENTAL`. Déclenchez la compaction et la récupération complète de la freelist à la demande :

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

<details>
<summary>Ressources de marque et identité visuelle (<code>assets/brand/</code>)</summary>

Toutes les icônes et bannières suivent le système de design du dépôt ([`design.md`](design.md) et [`assets/brand/DESIGN_PHILOSOPHY.md`](assets/brand/DESIGN_PHILOSOPHY.md)) : Obsidian (`#13161D`), Warm Paper (`#F4F5F7`), Terracotta (`#C2410C` / `#EA580C`), Teal (`#0F766E` / `#14B8A6`) et Amber (`#B45309` / `#F59E0B`).

| Ressource | Source et export | Cibles synchronisées |
| :--- | :--- | :--- |
| **Logo général** | [`assets/brand/logo.svg`](assets/brand/logo.svg), [`logo.png`](assets/brand/logo.png) | `web/logo.png` (128px), `web/favicon.png` (32px) |
| **Logo serveur MCP** | [`assets/brand/mcp-logo.svg`](assets/brand/mcp-logo.svg), [`mcp-logo.png`](assets/brand/mcp-logo.png) | `web/mcp-logo.png` (servi par `mcp.rs` sur `/logo.png`) |
| **Logo extension** | [`assets/brand/extension-logo.svg`](assets/brand/extension-logo.svg), [`extension-logo.png`](assets/brand/extension-logo.png) | `extension/icons/icon{16,32,48,128}.png` |
| **Bannière du dépôt** | [`assets/brand/banner.png`](assets/brand/banner.png) (1600x480) | Aperçu social GitHub et notes de version |

<p align="center">
  <img src="assets/brand/banner.png" alt="Bannière éditoriale du dépôt Gemini Omni" width="100%">
</p>

</details>

## Licence

Distribué sous [licence MIT](LICENSE).
