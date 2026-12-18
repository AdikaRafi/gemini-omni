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

**Gemini Omni** compile en un seul démon Rust réunissant une passerelle Gemini Web2API multi-comptes (`:8081`), un serveur MCP PC local (`:8767`) avec tunnel Tailscale ou Cloudflare en option, une Admin SPA embarquée dans le binaire via `rust-embed` (`:8768`), et une recherche `SKILL.md` sous SQLite FTS5.

> **Avis plateforme & conditions d'utilisation :** Gemini Omni est conçu **Windows-first** (`win32job`, Windows UI Automation, scripts PowerShell et CI Windows), tout en compilant depuis les sources sur **macOS** et **Linux** (poste de travail ou serveur headless). La passerelle Web2API utilise les cookies de session du navigateur ; utilisez-la de manière responsable et à vos propres risques vis-à-vis des conditions d'utilisation du fournisseur.

## Sommaire

- [Aperçu du tableau de bord](#aperçu-du-tableau-de-bord)
- [Capacités](#capacités)
- [Matrice de compatibilité OS](#matrice-de-compatibilité-os)
- [Guide d'installation (De 0 à Avancé)](#guide-dinstallation-de-0-à-avancé)
  - [Niveau 1 : Débutant (Depuis zéro)](#niveau-1--débutant-depuis-zéro)
  - [Niveau 2 : Intermédiaire (Clients IA, Multi-comptes, Tunnels, Démarrage auto)](#niveau-2--intermédiaire-clients-ia-multi-comptes-tunnels-démarrage-auto)
  - [Niveau 3 : Avancé (Feature flags, MCP Zero-Trust, Variables d'env, Exploitation)](#niveau-3--avancé-feature-flags-mcp-zero-trust-variables-denv-exploitation)
  - [Dépannage de l'installation](#dépannage-de-linstallation)
- [Services et ports](#services-et-ports)
- [Architecture](#architecture)
- [Commandes CLI](#commandes-cli)
- [Utilisation de la passerelle API](#utilisation-de-la-passerelle-api)
- [Sécurité et maintenance](#sécurité-et-maintenance)
- [Licence](#licence)

## Aperçu du tableau de bord

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Tableau de bord local Admin SPA de Gemini Omni (données de démonstration assainies)" width="100%">
</p>

<sub>Capture statique réalisée avec des données de démonstration assainies en mode sombre : cartes de pool multi-comptes, trafic 24h, indicateurs RAM/CPU/skills et état du tunnel.</sub>

## Capacités

- **68 outils PC locaux intégrés** répartis en 14 catégories (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` et `Skills`).
- **Pool multi-comptes et bascule automatique** avec étiquettes de niveau, routage par priorité, récupération sur refroidissement 429/401, limites horaires/journalières souples et synchronisation des cookies via extension navigateur.
- **Hub de plugins MCP externes** avec découverte progressive de `SKILL.md` indexée par SQLite FTS5 (`porter unicode61` et `trigram`).
- **Sécurité fail-closed par défaut en `v0.6.1` :** jetons HMAC TTL scopés (`omni1.*`), lecture du dernier `X-Forwarded-For` sur proxy loopback, blocage des chemins système/secrets, file d'approbation, instantanés d'annulation et masquage `SecretScrubber`.

## Matrice de compatibilité OS

Basée directement sur le code source (`Cargo.toml`, `crates/*`, `.github/workflows/ci.yml`) :

| Système d'exploitation | Niveau de support | Fonctions incluses | Notes et limites par OS |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Tier 1 (Principal & CI)** | Démon complet, 68 outils, isolation `win32job`, UI Automation (`inspect_ui`, `click_element`), icône système, `cdp-login`, scripts PowerShell (`start.ps1`, `install-autostart.ps1`, `swap-restart.ps1`, `cutover-to-prod.ps1`) | Vérifié sur GitHub Actions (`windows-latest`). Requiert Microsoft C++ Build Tools pour l'éditeur de liens MSVC. |
| **macOS (Apple Silicon / Intel)** | **Tier 2 (Depuis les sources)** | Démon cœur (`serve`), passerelle LLM (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 intégré, `connect`, `launch`, `relay`, `mcp-token`, tunnel Tailscale/Cloudflare, `cdp-login` (détection auto Chrome/Brave/Chromium/Edge dans `/Applications`) | `inspect_ui`/`click_element` (UIA) et `win32job` sont réservés à Windows. Scripts PowerShell non utilisés (binaire direct ou `launchd`). Les outils écran/souris/clavier (`xcap`/`enigo`) nécessitent les autorisations Enregistrement de l'écran et Accessibilité. |
| **Linux Desktop (X11 / Wayland)** | **Tier 2 (Depuis les sources)** | Démon cœur, passerelle LLM, MCP, Admin SPA, SQLite FTS5 intégré, `cdp-login` (détection auto `/usr/bin/google-chrome`, `brave-browser`, `chromium`), `open_application` (`xdg-open`), suivi RSS `/proc/self/statm` | `inspect_ui`/`click_element` (UIA) et `win32job` sont réservés à Windows. La compilation avec `tray` par défaut requiert les bibliothèques de développement GTK3 et AppIndicator. |
| **Linux Headless / VPS** | **Tier 2 (Build minimal)** | Passerelle LLM (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 intégré, `mcp-token`, tunnel Tailscale/Cloudflare, `telegram` en option | Compiler avec `--no-default-features` pour exclure `tray-icon` et les dépendances graphiques. Synchroniser les cookies via tunnel SSH vers `127.0.0.1:8768`. |

---

## Guide d'installation (De 0 à Avancé)

### Niveau 1 : Débutant (Depuis zéro)

Gemini Omni utilise **Rust Edition 2024** et requiert **Rust 1.85 ou supérieur** (`rustc --version`).

#### Étape 0 : Installer les prérequis

<details open>
<summary><strong>Windows 10 / 11 (Recommandé)</strong></summary>

1. Ouvrez **PowerShell** et installez Git et Rustup :
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
2. Installez **Microsoft C++ Build Tools** (charge **Développement Desktop en C++**) :
   ```powershell
   winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
3. Rouvrez PowerShell et vérifiez (`rustc` >= `1.85.0`) :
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
<summary><strong>Linux Desktop et VPS Headless</strong></summary>

```bash
# Ubuntu / Debian (Desktop avec tray/GUI)
sudo apt update && sudo apt install -y git build-essential pkg-config libgtk-3-dev libayatana-appindicator3-dev libxdo-dev

# Ubuntu / Debian (VPS Headless)
sudo apt update && sudo apt install -y git build-essential

# Fedora (Desktop)
sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel

# Arch Linux (Desktop)
sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool

# Installer Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

</details>

#### Étape 1 : Cloner et compiler

```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni

# Build standard (Windows / macOS / Linux Desktop)
cargo build --release

# Ou build minimal pour Linux Headless / VPS
cargo build --release --no-default-features
```

Binaire généré : `target\release\gemini-omni.exe` (Windows) ou `./target/release/gemini-omni` (macOS/Linux).

#### Étape 2 : Démarrer le démon

```powershell
# Windows (arrière-plan)
.\scripts\start.ps1
.\scripts\start.ps1 -Status
.\scripts\start.ps1 -Stop
```

```bash
# macOS / Linux (premier plan)
./target/release/gemini-omni serve
```

Au premier lancement, les fichiers `config.json`, `omni.db`, `admin-token.txt` (tableau de bord et extension) et `secret-token.txt` (passerelle et MCP) sont générés automatiquement. Conservez les deux fichiers de jetons confidentiels.

#### Étape 3 : Relier votre premier compte Google Gemini

- **Option A (Extension navigateur `extension/`) :** Ouvrez `chrome://extensions` (ou `brave://extensions` / `edge://extensions`), activez le **Mode développeur**, cliquez sur **Charger l'extension non empaquetée** et sélectionnez `extension/`. Connectez-vous sur `https://gemini.google.com/app`, ouvrez le popup **Gemini Omni Cookie Sync**, collez le contenu de `admin-token.txt` et cliquez sur **Sync to Gemini Omni**.
- **Option B (Connexion CDP en CLI) :** Exécutez `./target/release/gemini-omni cdp-login --account main --label "Primary"` et connectez-vous dans la fenêtre Chromium isolée.

#### Étape 4 : Ouvrir le tableau de bord et vérifier

Ouvrez `http://127.0.0.1:8768/`, connectez-vous avec `admin-token.txt`, puis lancez :

```bash
./target/release/gemini-omni status --json
./target/release/gemini-omni doctor --json
./target/release/gemini-omni models sync
```

---

### Niveau 2 : Intermédiaire (Clients IA, Multi-comptes, Tunnels, Démarrage auto)

- **Connecter automatiquement les clients IA (`connect`) :**
  ```bash
  ./target/release/gemini-omni connect all              # Aperçu sécurisé (secrets masqués)
  ./target/release/gemini-omni connect claude --write   # claude | opencode | codex | cursor | all
  ./target/release/gemini-omni connect claude --remove  # Retrait propre
  ```
- **Lancement isolé et relais sous-agents (`launch`, `relay`) :**
  ```bash
  ./target/release/gemini-omni launch claude --dry-run
  ./target/release/gemini-omni launch claude
  ./target/release/gemini-omni relay install --target antigravity
  ```
- **Pool multi-comptes :** Ajoutez des comptes via **Sync All Tabs** ou `cdp-login --account backup1` et choisissez `gateway.routing_strategy` (`priority_failover`, `round_robin`, `pinned`) dans l'Admin SPA.
- **Accès MCP distant via tunnel :**
  ```bash
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
  ./target/release/gemini-omni serve --tunnel cloudflare
  ./target/release/gemini-omni tunnel status --json
  ```
- **Démarrage automatique par OS :**
  - **Windows :** `.\scripts\install-autostart.ps1 -Enable` (désactiver avec `-Disable`).
  - **macOS :** Créez `~/Library/LaunchAgents/com.gemini-omni.plist` pointant vers `gemini-omni serve --data-dir <chemin>` et chargez-le avec `launchctl load -w`.
  - **Linux :** Créez `~/.config/systemd/user/gemini-omni.service` puis activez avec `systemctl --user enable --now gemini-omni` (sur VPS, ajoutez `loginctl enable-linger "$USER"`).

---

### Niveau 3 : Avancé (Feature flags, MCP Zero-Trust, Variables d'env, Exploitation)

- **Cargo feature flags :** `cdp-browser`, `tray` et `telegram` sont actifs par défaut. Sur serveur minimal, utilisez `--no-default-features` (avec `--features telegram` ou `--features cdp-browser` selon besoin).
- **Jetons MCP Zero-Trust HMAC TTL (`mcp-token`) :**
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ./target/release/gemini-omni mcp-token --ttl 2h --scope full --ip 203.0.113.10 --json
  ```
- **Skills et plugins MCP externes :** `skills sync`, `skills search "<requête>"`, `plugins list`, `plugins enable <id>`, `plugins sync`.
- **Variables d'environnement :** `OMNI_CDP_BROWSER_BIN` (chemin du navigateur), `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS` (intervalle maintenance SQLite), `GEMINI_OMNI_TELEGRAM_TOKEN`, `GEMINI_OMNI_TELEGRAM_CHATS`, `GEMINI_OMNI_LOOPBACK_UPSTREAM`.
- **Mises à jour et maintenance SQLite :** Sous Windows, utilisez `scripts/swap-restart.ps1` ou `scripts/cutover-to-prod.ps1`. Compactage WAL manuel :
  ```bash
  curl -X POST "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" \
    -H "x-admin-token: $(cat admin-token.txt)"
  ```

### Dépannage de l'installation

<details>
<summary><strong>Problèmes courants par système d'exploitation</strong></summary>

| Problème | OS | Solution |
| :--- | :--- | :--- |
| `feature edition2024 is required` | Tous | Rust est inférieur à 1.85. Lancez `rustup update stable`. |
| `linker 'link.exe' not found` | Windows | Installez Visual Studio Build Tools avec **Développement Desktop en C++**. |
| `running scripts is disabled` | Windows | Exécutez `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`. |
| `HTTP 401 Unauthorized` sur `:8081` | Tous | Depuis `v0.6.1`, `:8081` est fail-closed. Envoyez `Authorization: Bearer <secret-token.txt>`. |
| Échec des captures d'écran / saisie | macOS | Accordez **Enregistrement de l'écran** et **Accessibilité** dans Réglages Système. |
| Erreur sur `gtk-sys` / `libappindicator` | Linux | Installez `libgtk-3-dev libayatana-appindicator3-dev` ou compilez avec `--no-default-features`. |
| Synchroniser les cookies sur VPS Headless | Linux | Redirigez le port (`ssh -L 8768:127.0.0.1:8768 user@vps`) puis synchronisez depuis votre navigateur local avec le `admin-token.txt` du VPS. |

</details>

---

## Services et ports

| Symbole | Service | Adresse | Rôle |
| :---: | :--- | :--- | :--- |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo général Gemini Omni"> | **Passerelle LLM** | `http://127.0.0.1:8081` | Points d'accès OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`, `/v1/messages/count_tokens`), Google (`/v1beta/models`) et `/v1/agent/run` avec pool multi-comptes, bascule 429/401 et jusqu'à 6 images jointes par requête. |
| <img src="assets/brand/mcp-logo.svg" width="28" height="28" alt="Logo serveur MCP Gemini Omni"> | **Serveur MCP PC** | `http://127.0.0.1:8767` | Streamable HTTP (`/mcp`, `/{token}/mcp`), SSE (`/sse`, `/{token}/sse`), métadonnées d'icône (`/logo.png`) et `/health` minimal sans authentification pour les outils PC locaux et plugins MCP externes. |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo Admin SPA Gemini Omni"> | **Admin SPA & Agent** | `http://127.0.0.1:8768` | Tableau de bord localhost uniquement (ressources intégrées via `rust-embed`) pour routage, limites d'usage, plugins, skills, portée d'accès, approbations, instantanés d'annulation et chat agent local. |
| <img src="assets/brand/extension-logo.svg" width="28" height="28" alt="Logo extension Cookie Sync Gemini Omni"> | **Extension Cookie Sync** | `extension/` (MV3) | Extension Chromium (`v3.0.0`) qui synchronise les cookies de session Google multi-comptes, jetons XSRF et niveaux de modèles Gemini détectés directement vers `127.0.0.1:8768`. |

## Architecture

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/architecture-light.svg">
    <img src="assets/readme/architecture-light.svg" alt="Architecture workspace 7 crates de Gemini Omni" width="100%">
  </picture>
</p>

L'espace de travail regroupe 7 crates : `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills` et `omni-tools`.

## Commandes CLI

| Commande | Résumé |
| :--- | :--- |
| `serve` | Démarre la passerelle (`:8081`), MCP (`:8767`) et Admin (`:8768`) dans un seul démon |
| `doctor` | Vérifie l'état d'exécution, SQLite FTS5 et les racines locales AGY (`--json`, `--live-probe`) |
| `status` | Affiche l'état et la version du démon (`--json`) |
| `skills` | Synchronise et recherche les AGY / Open Agent Skills indexés dans SQLite FTS5 (`sync`, `search`) |
| `plugins` | Découvre, active, désactive et synchronise les plugins externes (REA, `rust-anything`, AGY, Claude) |
| `models` | Inspecte ou synchronise les modèles Gemini Web par compte dans `omni.db` (`sync`, `list`) |
| `tunnel` | Inspecte ou arrête le tunnel MCP Tailscale ou Cloudflare (`status`, `stop`) |
| `mcp-token` | Génère un jeton HMAC TTL sans état (`omni1.*`, `full` ou `readonly`, `--ip` en option) |
| `cdp-login` | Ouvre une fenêtre Chromium isolée via CDP (`--account <id>`) |
| `connect` | Génère, écrit ou supprime les configurations client (`claude`, `opencode`, `codex`, `cursor` ou `all`) |
| `launch` | Lance `claude` ou `agy` dans un environnement Gemini Omni isolé (`--dry-run` pris en charge) |
| `relay` | Installe les fichiers relais de sous-agents adaptés aux niveaux pour `antigravity` ou `claude` |

## Utilisation de la passerelle API

Depuis `v0.6.1`, `:8081` est **fail-closed par défaut** : lorsque `gateway.api_keys` est vide, `gateway.allow_unauthenticated_localhost` reste à `false`, les clients doivent donc transmettre le jeton de `secret-token.txt` (ou définir explicitement `gateway.allow_unauthenticated_localhost = true` dans `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Bonjour"}]}'
```

<details>
<summary>Exemples SDK Python OpenAI &amp; API Google Gemini</summary>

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

Pour les clients compatibles Gemini, définissez l'URL de base sur `http://127.0.0.1:8081` et appelez `/v1beta/models/{model}:generateContent` avec `x-goog-api-key`.

</details>

## Sécurité et maintenance

- **Contrôle d'accès MCP :** Jetons HMAC-SHA256 TTL scopés (`omni1.*`, `readonly` ou `full`, liaison IP en option), analyse du dernier `X-Forwarded-For` valide uniquement si le pair TCP direct est en loopback (`127.0.0.1` ou `::1`), CORS `Origin` strict et `Fail2BanStore`.
- **Authentification fail-closed et rotation atomique :** Le TOTP Admin refuse la connexion avec HTTP `503` s'il est activé alors que `admin-totp.txt` est absent ou vide. La rotation d'urgence réécrit les jetons de façon atomique et rafraîchit `SecretScrubber`.
- **Contrôles des chemins et outils :** Les répertoires système protégés et les fichiers secrets (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`, `config.json`, `omni.db`) sont bloqués. Les outils destructifs exigent une approbation et créent des instantanés d'annulation, tandis que `SecretScrubber` masque les jetons dans les journaux et sorties d'outils.

<details>
<summary>Ressources de marque &amp; Identité visuelle (<code>assets/brand/</code>)</summary>

Toutes les icônes et bannières suivent le système de design du dépôt ([`design.md`](design.md) et [`assets/brand/DESIGN_PHILOSOPHY.md`](assets/brand/DESIGN_PHILOSOPHY.md)) : Obsidian (`#13161D`), Warm Paper (`#F4F5F7`), Terracotta (`#C2410C` / `#EA580C`), Teal (`#0F766E` / `#14B8A6`) et Amber (`#B45309` / `#F59E0B`).

| Ressource | Source &amp; Export | Cibles synchronisées |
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
