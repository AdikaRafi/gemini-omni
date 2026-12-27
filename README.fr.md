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
  <a href="https://github.com/AdikaRafi/gemini-omni/releases/latest"><img src="https://img.shields.io/github/v/release/AdikaRafi/gemini-omni?style=flat-square&color=0F766E&label=release" alt="Dernière version"></a>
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

| Section | Contenu principal | Idéal pour |
| :--- | :--- | :--- |
| [Aperçu du tableau de bord](#aperçu-du-tableau-de-bord) | Interface Control Plane locale (sans chat local superflu) | Premier aperçu |
| [Capacités](#capacités) | 68 outils PC, multi-comptes, Funnel, System Tray, skills FTS5 | Vue d'ensemble |
| [Matrice de compatibilité OS](#matrice-de-compatibilité-os) | Support Windows (Tier 1), macOS, Linux Desktop et VPS Headless | Vérification OS |
| [Guide d'installation (Depuis zéro)](#guide-dinstallation-depuis-zéro) | Prompt Agent IA, installation rapide 1 ligne et étapes manuelles | Démarrage rapide |
| [Connecter à Gemini (Add MCP Server)](#connecter-à-gemini-add-mcp-server) | Ajouter l'URL HTTPS Tailscale Funnel dans Gemini | Utilisateurs Gemini |
| [Ajouter des Skills & Plugins manuellement](#ajouter-des-skills--plugins-manuellement) | Créer `SKILL.md`, éditer `mcp_servers.json` ou `plugin.json` | Personnalisation |
| [Configuration MCP dans Gemini Omni](#configuration-mcp-dans-gemini-omni) | Endpoints, modes d'exposition et clients IA (Claude, Codex, OpenCode, Cursor) | Setup clients |
| [Configuration du tunnel distant (Tailscale & Cloudflare)](#configuration-du-tunnel-distant-tailscale--cloudflare) | Tailscale Funnel par défaut (`https://*.ts.net`) et Cloudflare | Accès HTTPS |
| [Options supplémentaires](#options-supplémentaires) | Multi-comptes, démarrage auto Windows, System Tray Exit et options | Tuning |
| [Dépannage](#dépannage) | Solutions Tailscale, Funnel, SmartScreen et ports | Résolution |
| [Services et ports](#services-et-ports) | Carte des ports (`:8081`, `:8767`, `:8768`) | Référence |
| [Architecture](#architecture) | Schéma du workspace Rust 7 crates | Contributeurs |
| [Commandes CLI](#commandes-cli) | Toutes les sous-commandes `gemini-omni` (`autostart`, `connect`, etc.) | Automatisation |
| [Utilisation de la passerelle API](#utilisation-de-la-passerelle-api) | Exemples OpenAI / Anthropic / Gemini API | Intégration |
| [Sécurité et maintenance](#sécurité-et-maintenance) | Fail-closed par défaut, jetons TTL et compaction SQLite | Audit sécurité |
| [Licence](#licence) | Licence MIT | Légal |

## Aperçu du tableau de bord

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/dashboard.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/dashboard-light.png">
    <img src="assets/readme/dashboard.png" alt="Tableau de bord local Admin SPA de Gemini Omni en mode sombre et clair adaptatif (données de démonstration assainies)" width="100%">
  </picture>
</p>

<sub>Aperçu adaptatif sombre/clair avec des données de démonstration assainies : cartes de pool multi-comptes, trafic 24h, indicateurs RAM/CPU/skills et état du tunnel.</sub>

<table>
  <tr>
    <td width="50%">
      <img src="assets/readme/connect-gemini.png" alt="Panneau Connecter les clients IA de Gemini Omni avec Gemini Add MCP Server" width="100%">
      <br><sub><strong>Connecteurs IA</strong> : Configurations prêtes à copier pour Gemini Add MCP Server, Claude Code, Cursor, OpenCode et Codex.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/skills-fts5.png" alt="Registre des Skills Gemini Omni avec recherche SQLite FTS5" width="100%">
      <br><sub><strong>Registre Skills (FTS5)</strong> : Indexation locale de <code>SKILL.md</code> avec recherche plein texte et trigramme rapide.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="assets/readme/plugins-mcp.png" alt="Hub de plugins MCP Gemini Omni avec schémas en cache et démarrage stdio à la demande" width="100%">
      <br><sub><strong>Hub Plugins MCP</strong> : Schémas d'outils mis en cache sur disque, lancement stdio à la demande et nettoyage automatique.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/usage-limits.png" alt="Vue Utilisation et limites multi-comptes de Gemini Omni" width="100%">
      <br><sub><strong>Utilisation &amp; Limites</strong> : Suivi des quotas multi-comptes, latence détaillée et basculement automatique.</sub>
    </td>
  </tr>
</table>

## Capacités

- **Empreinte Rust native ultra-légère (`v0.6.4`) :** Binaire unique `lto = "fat"` (~7,1 Mo ; ~7,4 Mo au total avec Admin SPA, extension et scripts), sans surcharge Electron ni WebView2.
- **Hub MCP paresseux à la demande & Win32 Job Object Reaper :** Met en cache les schémas `tools/list` dans `mcp_tool_cache.json` (0 processus Node.js/Python au repos), démarre les plugins stdio uniquement à l'appel et ferme proprement les arborescences inactives après 120s (`server.mcp_stdio_idle_timeout_secs`).
- **SQLite auto-compactant & stockage borné :** Plafond WAL à 2 Mo (`journal_size_limit`), optimisation FTS5 automatique (`optimize`) + `VACUUM`, et budget global `undo/` limité à 8 Mo.
- **Toujours prêt sous Windows :** Démarrage automatique Windows activé par défaut avec relance Tailscale Funnel (`https://*.ts.net`) et icône System Tray native (ouvrir le tableau de bord, copier l'URL MCP, quitter proprement).
- **Control Plane ciblé (sans chat local) :** Tableau de bord dédié aux **Skills (FTS5)**, **Plugins MCP**, **Pool multi-comptes** et **Connecteurs IA** (`Gemini Add MCP Server`, Claude Code, OpenCode, Codex, Cursor).
- **68 outils PC locaux intégrés** répartis en 14 catégories (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context` et `Skills`).
- **Sécurité fail-closed par défaut :** Jetons HMAC TTL scopés (`omni1.*`), lecture du dernier `X-Forwarded-For`, blocage des chemins système/secrets, file d'approbation, instantanés d'annulation et `SecretScrubber`.

### Empreinte mesurée (v0.6.4)

| Indicateur | Mesure | Détails / Notes |
| :--- | :--- | :--- |
| **RAM du démon (Repos)** | **9,28 Mo WS** (`11,23 Mo` privés) | Réduite à **1,57 Mo WS** (`12,01 Mo` privés ; `12,05 Mo` avec `conhost.exe`) après maintenance ; `0` processus Node.js/Python au repos |
| **Paquet de release (Dist)** | **7,41 Mo** | `gemini-omni.exe` `7,09 Mo` (`lto = "fat"`), `web/` `0,25 Mo`, `extension/` `0,04 Mo`, `scripts/` `0,03 Mo` |
| **Données runtime (après Vacuum)** | **3,04 Mo** | `omni.db` `2,24 Mo` (`274` skills FTS5), `mcp_tool_cache.json` `0,45 Mo`, `undo/` `0,23 Mo`, `logs/` `0,10 Mo`, `omni.db-wal` `0 Mo` |
| **Empreinte disque totale** | **10,45 Mo** | Distribution + données runtime actives mesurées sous Windows 11 x64 |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/benchmark-ram.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/benchmark-ram-light.png">
    <img src="assets/readme/benchmark-ram.png" alt="Benchmark mémoire RAM et disque de Gemini Omni v0.6.4 sous Windows 11 x64" width="100%">
  </picture>
</p>

<sub>Empreinte RAM et disque mesurée pour v0.6.4 sous Windows 11 x64 : 9,28 Mo Working Set au repos (1,57 Mo après trim), 0 processus Node.js/Python inactifs et 10,45 Mo sur disque.</sub>

## Matrice de compatibilité OS

Basée directement sur le code source (`Cargo.toml`, `crates/*`, `.github/workflows/ci.yml`) :

| Système d'exploitation | Niveau de support | Fonctions incluses | Notes et limites par OS |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Tier 1 (Principal & CI)** | Démon complet, 68 outils, isolation `win32job`, UI Automation (`inspect_ui`, `click_element`), icône système, `cdp-login`, scripts PowerShell (`start.ps1`, `install-autostart.ps1`, `swap-restart.ps1`, `cutover-to-prod.ps1`) | Vérifié sur GitHub Actions (`windows-latest`). Requiert Microsoft C++ Build Tools pour l'éditeur de liens MSVC. |
| **macOS (Apple Silicon / Intel)** | **Tier 2 (Depuis les sources)** | Démon cœur (`serve`), passerelle LLM (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 intégré, `connect`, `launch`, `relay`, `mcp-token`, tunnel Tailscale/Cloudflare, `cdp-login` (détection auto Chrome/Brave/Chromium/Edge dans `/Applications`) | `inspect_ui`/`click_element` (UIA) et `win32job` sont réservés à Windows. Scripts PowerShell non utilisés (binaire direct ou `launchd`). Les outils écran/souris/clavier (`xcap`/`enigo`) nécessitent les autorisations Enregistrement de l'écran et Accessibilité. |
| **Linux Desktop (X11 / Wayland)** | **Tier 2 (Depuis les sources)** | Démon cœur, passerelle LLM, MCP, Admin SPA, SQLite FTS5 intégré, `cdp-login` (détection auto `/usr/bin/google-chrome`, `brave-browser`, `chromium`), `open_application` (`xdg-open`), suivi RSS `/proc/self/statm` | `inspect_ui`/`click_element` (UIA) et `win32job` sont réservés à Windows. La compilation avec `tray` par défaut requiert les bibliothèques de développement GTK3 et AppIndicator. |
| **Linux Headless / VPS** | **Tier 2 (Build minimal)** | Passerelle LLM (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 intégré, `mcp-token`, tunnel Tailscale/Cloudflare, `telegram` en option | Compiler avec `--no-default-features` pour exclure `tray-icon` et les dépendances graphiques. Synchroniser les cookies via tunnel SSH vers `127.0.0.1:8768`. |

---

## Guide d'installation (Depuis zéro)

Vous **n'avez pas besoin** d'expérience préalable avec Rust ou les serveurs pour installer Gemini Omni. Avec une **release précompilée**, comptez **~10 Mo** **sans Rust ni compilateur C++**. Compiler depuis les sources (solution de repli) prend environ **10 à 15 minutes** et ~**5 à 12 Go** sous Windows.

### Méthode la plus rapide : Laisser un agent IA l'installer

Si vous utilisez déjà un agent de code IA (**Claude Code**, **Cursor**, **Antigravity**, **OpenCode** ou **Codex**), copiez-collez ce prompt. L'agent vérifiera votre OS, installera les outils manquants, compilera Gemini Omni et s'arrêtera uniquement pour vous guider lors de la connexion Google.

```text
Installe et configure Gemini Omni (https://github.com/AdikaRafi/gemini-omni) sur mon ordinateur.

Suis ces étapes et explique ce que tu fais en langage simple :
1. Détecte mon système d'exploitation (Windows, macOS, Linux Desktop ou VPS Linux sans interface) et l'architecture CPU.
2. **Privilégie d'abord la release précompilée (sans Rust ni C++, ~10 Mo) :**
   - Utilise les URLs directes sur https://github.com/AdikaRafi/gemini-omni/releases/latest (évite les limites `api.github.com` ; vérifie SHA256 via `SHA256SUMS.txt`).
   - Windows (x86_64) : `irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex` (dossier par défaut `%LOCALAPPDATA%\GeminiOmni`).
   - macOS / Linux (x86_64) : `curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh` (VPS headless : `| GEMINI_OMNI_HEADLESS=1 sh` ; par défaut `~/.local/share/gemini-omni` ; macOS : `xattr -d com.apple.quarantine` si nécessaire).
   - Si l'installation réussit, passe directement à l'étape 4.
3. **Solution de repli (compiler UNIQUEMENT s'il n'existe pas encore de release compatible, ex. HTTP 404, ou sur demande) :**
   - Vérifie/installe Git, Rust/Cargo stable récent (`tray-icon 0.28` requiert Rust 1.92+ en desktop ; edition2024 1.85+ min.) et les outils C/C++ (demande avant admin/sudo).
   - Dépendances Linux : `pkg-config libclang-dev libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libgbm-dev libxdo-dev libgtk-3-dev libayatana-appindicator3-dev`.
   - Clone le dépôt et lance `cargo build --release` (VPS headless : `--no-default-features`).
4. Démarre le daemon (Windows : `.\scripts\start.ps1`, détecte le binaire précompilé et `target\release` ; macOS/Linux : `<binary> serve --data-dir <dir>` en arrière-plan).
5. Fais `cd` dans le dossier d'installation (`%LOCALAPPDATA%\GeminiOmni`, `~/.local/share/gemini-omni` ou le dépôt cloné), attends les ports 8081, 8767 et 8768, puis lance `<binary> status --json` et `<binary> doctor --json` depuis ce dossier.
6. Fais une pause pour me guider lors de la connexion Google Gemini (`<install_dir>/extension/` ou `cdp-login --account main --label "Primary"` dans `<install_dir>`). Ne lis, n'affiche et n'envoie JAMAIS `admin-token.txt` ou `secret-token.txt` hors de ma machine.
7. Vérifie que **Tailscale + Funnel** sont installés et actifs. Pour éviter que Tailscale ne ralentisse ou ne détourne le Wi-Fi/DNS local (sans impacter Funnel), lance `tailscale set --accept-dns=false` ; sous Windows, demande mon accord avant d'exécuter PowerShell en administrateur pour passer `InterfaceMetric` de l'adaptateur `Tailscale` à `100` (IPv4 & IPv6) puis `ipconfig /flushdns`. Active le **démarrage auto Windows** (`scripts\install-autostart.ps1 -Enable`, activé par défaut) et vérifie l'icône **System Tray** (clic droit pour ouvrir le tableau de bord ou quitter).
8. Après confirmation, lance `models sync` dans `<install_dir>`, affiche les instructions **Gemini (Add MCP Server)** (`connect gemini`) et demande si je souhaite connecter des clients IA (`connect claude|cursor|opencode|codex|all --write`) ou ajouter des skills/plugins manuels.
```

**Installation rapide (précompilé, sans Rust, avec Tailscale Funnel & démarrage auto Windows ON) :** Windows : `irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex` · macOS/Linux : `curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh` *(requiert une GitHub Release `v*` publiée par `.github/workflows/release.yml` ; options `GEMINI_OMNI_NO_AUTOSTART=1` ou `GEMINI_OMNI_SKIP_TAILSCALE=1`)*.

---

### Installation manuelle étape par étape

**Comment ouvrir un terminal ?**
- **Windows :** Appuyez sur `Win`, tapez `PowerShell` et ouvrez **Windows PowerShell** (ou **Terminal**).
- **macOS :** Appuyez sur `Cmd + Espace`, tapez `Terminal` et appuyez sur `Entrée`.
- **Linux :** Ouvrez **Terminal** depuis le menu d'applications (`Ctrl + Alt + T`).

#### Option A : Téléchargement manuel sans Rust ni compilation (Recommandé)

Aucun besoin de **Git, Rust/Cargo ou C++ Build Tools** :
1. Téléchargez l'archive correspondante depuis la [dernière GitHub Release](https://github.com/AdikaRafi/gemini-omni/releases/latest) : `gemini-omni-windows-x86_64.zip`, `gemini-omni-macos-aarch64.tar.gz`, `gemini-omni-macos-x86_64.tar.gz`, `gemini-omni-linux-x86_64.tar.gz` ou `gemini-omni-linux-x86_64-headless.tar.gz` (~3,3 à 4,3 Mo).
2. Extrayez l'archive dans un dossier permanent (ex. `C:\GeminiOmni` ou `~/gemini-omni`).
3. Lancez directement Gemini Omni :
   - **Windows (PowerShell dans le dossier extrait) :** `Get-ChildItem -Recurse -File | Unblock-File`, optionnel `winget install --id Tailscale.Tailscale -e --source winget` et recommandé `tailscale set --accept-dns=false` (évite les latences DNS sans affecter Funnel ; si besoin, lancez aussi `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` dans PowerShell en **Administrateur**), `.\scripts\install-autostart.ps1 -Enable`, puis `.\scripts\start.ps1`.
   - **macOS / Linux :** `chmod +x ./gemini-omni` (macOS : `xattr -d com.apple.quarantine ./gemini-omni 2>/dev/null || true`), puis `./gemini-omni serve --data-dir .`.
4. Ignorez les étapes 1 et 2 (compilation depuis les sources) et passez directement à la connexion du compte Google.

#### Option B : Compiler depuis les sources (Optionnel)

#### Étape 1 : Installer les outils de base (Choisissez votre OS)

Gemini Omni utilise **Rust Edition 2024** : il faut **Git**, un **compilateur C/C++** et **Rust 1.85 ou supérieur**.

<details open>
<summary><strong>Windows 10 / 11 (Recommandé)</strong></summary>

1. Ouvrez **PowerShell** et lancez :
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
   *(Appuyez sur `Entrée` si Rustup demande un choix par défaut.)*
2. Installez **Microsoft C++ Build Tools** (requis pour générer les fichiers `.exe`) :
   - Téléchargez [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), cochez **Desktop development with C++** et installez, ou lancez :
     ```powershell
     winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```
3. **Fermez puis rouvrez PowerShell**, et vérifiez :
   ```powershell
   git --version
   rustc --version
   cargo --version
   ```
   `rustc --version` doit afficher `1.85.0` ou plus (sinon `rustup update stable`).

</details>

<details>
<summary><strong>macOS (Apple Silicon &amp; Intel)</strong></summary>

1. Installez Xcode Command Line Tools : `xcode-select --install`
2. Installez **Rust** :
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
3. Vérifiez `git --version`, `rustc --version` (`>= 1.85.0`) et `cargo --version`.

</details>

<details>
<summary><strong>Linux Desktop (Ubuntu/Debian, Fedora, Arch)</strong></summary>

1. Installez Git, le compilateur C, `pkg-config` et les bibliothèques GTK/X11 :
   ```bash
   # Ubuntu / Debian
   sudo apt update && sudo apt install -y git build-essential pkg-config libclang-dev libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libgbm-dev libxdo-dev libgtk-3-dev libayatana-appindicator3-dev
   # Fedora
   sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel
   # Arch Linux
   sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool
   ```
2. Installez **Rust** et vérifiez les versions (`rustc >= 1.85.0`) :
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   git --version && rustc --version && cargo --version
   ```

</details>

<details>
<summary><strong>Linux Headless / VPS (Sans interface graphique)</strong></summary>

1. Installez seulement Git et le compilateur C (SQLite est déjà intégré) :
   ```bash
   sudo apt update && sudo apt install -y git build-essential   # Ubuntu/Debian
   sudo dnf install -y git gcc                                # Fedora
   sudo pacman -S --needed git base-devel                     # Arch
   ```
2. Installez **Rust** (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh && source "$HOME/.cargo/env"`). Ajoutez `--no-default-features` à l'Étape 2.

</details>

#### Étape 2 : Télécharger et compiler Gemini Omni

La première compilation prend **2 à 5 minutes**. Les nombreuses lignes `Compiling ...` sont normales.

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
# Linux Headless / VPS (build minimal)
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release --no-default-features
```

#### Étape 3 : Démarrer Gemini Omni

```powershell
# Windows (en arrière-plan)
.\scripts\start.ps1
.\scripts\start.ps1 -Status   # Vérifier l'état et la RAM
.\scripts\start.ps1 -Stop     # Arrêter
```
> Si Windows bloque les scripts `.ps1` : `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`

```bash
# macOS / Linux (gardez le terminal ouvert ; Ctrl+C pour arrêter)
./target/release/gemini-omni serve
```

Au premier lancement, 4 fichiers sont créés dans `gemini-omni` :

| Fichier | Rôle | À partager ? |
| :--- | :--- | :--- |
| `config.json` | Ports, routage, sécurité et tunnels | Non (local) |
| `omni.db` | Base SQLite locale (comptes, modèles, index de skills) | **Non (privé)** |
| `admin-token.txt` | Mot de passe du tableau de bord (`http://127.0.0.1:8768/`) et de l'extension | **Ne jamais partager** |
| `secret-token.txt` | Mot de passe des applications IA pour `:8081` et `:8767` | **Ne jamais partager** |

#### Étape 4 : Connecter votre compte Google Gemini

**Option A : Extension navigateur (la plus simple)**
1. Ouvrez `chrome://extensions`, `brave://extensions` ou `edge://extensions`.
2. Activez le **Mode développeur** (en haut à droite).
3. Cliquez sur **Charger l'extension non empaquetée** et choisissez le dossier `extension` dans `gemini-omni`.
4. Ouvrez [https://gemini.google.com/app](https://gemini.google.com/app) et connectez-vous à Google.
5. Cliquez sur l'icône **Gemini Omni Cookie Sync**, collez le contenu complet de `admin-token.txt` dans **Admin Token**, puis cliquez sur **Sync to Gemini Omni**.

**Option B : Commande CLI (sans extension)**
```powershell
# Windows
.\target\release\gemini-omni.exe cdp-login --account main --label "Primary"
```
```bash
# macOS / Linux
./target/release/gemini-omni cdp-login --account main --label "Primary"
```
Une fenêtre de navigateur s'ouvre pour vous connecter à Google ; la session est enregistrée automatiquement puis la fenêtre se ferme.

#### Étape 5 : Ouvrir le tableau de bord et vérifier

1. Ouvrez [http://127.0.0.1:8768/](http://127.0.0.1:8768/) et collez `admin-token.txt`.
2. Vérifiez la santé et synchronisez les modèles (sur Windows : `.\target\release\gemini-omni.exe`) :
   ```bash
   ./target/release/gemini-omni status --json
   ./target/release/gemini-omni doctor --json
   ./target/release/gemini-omni models sync
   ```
   Test de chat optionnel : `./target/release/gemini-omni doctor --live-probe`.

#### Étape 6 (Optionnel) : Relier vos applications IA

```bash
./target/release/gemini-omni connect all             # Aperçu sans modification
./target/release/gemini-omni connect claude --write  # claude | cursor | opencode | codex | all
./target/release/gemini-omni connect claude --remove # Annuler
```

---

### Configuration MCP dans Gemini Omni

Gemini Omni agit à la fois comme **serveur MCP** (`:8767` pour vos clients IA) et comme **hub MCP** (importe des serveurs MCP externes `stdio` / `http` et des plugins dans Gemini Omni).

- **Points de terminaison et auth (`:8767`) :** `/{token}/mcp` (Streamable HTTP), `/{token}/sse` (SSE, messages sur `/{token}/messages/`), `/mcp` et `/sse` avec `Authorization: Bearer <token>` ou `X-Api-Key: <token>`, ainsi que `/health`. Les paramètres `?token=` / `?access_token=` n'acceptent par défaut que les jetons HMAC TTL `omni1.*` (`server.mcp_allow_legacy_query_master_token: false`).
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ```
- **Client MCP générique (`mcp.json`) :**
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
- **Mode d'exposition (`server.mcp_exposure_mode`) :** Modifiable dans le tableau de bord (**Plugins & Tools** -> **Tool Policies**) ou via `PUT /api/mcp/exposure-mode` (`x-admin-token`) : `compact` (défaut : **9 méta-outils** `omni_discover_tools`, `omni_call_readonly`, `omni_batch_read`, `omni_call_tool`, `omni_run_pipeline`, `omni_job_start`, `omni_job_status`, `omni_ctx_query`, `omni_skills_router`), `curated` (9 méta-outils + jusqu'à 15 outils essentiels) ou `full` (tous les outils autorisés). Ajoutez des origines navigateur via `server.mcp_allowed_origins`.
- **Ajouter des serveurs MCP externes et plugins (`mcp_servers.json`) :** Depuis le tableau de bord (**Plugins & Tools** : activer **REA**, `rust-anything`, **AGY**, **Claude** ou ouvrir **Add or Manage Custom MCP Servers**), via CLI (`plugins list|enable|disable|sync`), via l'API Admin (`GET`/`POST /api/mcp-servers`, `DELETE /api/mcp-servers/{id}`) ou directement dans `mcp_servers.json` :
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
  Les outils importés sont préfixés `<server_id>__<tool_name>` (sous Windows, `npx`/`npm`/`uvx`/`bunx`/`.cmd`/`.bat` sont exécutés automatiquement via `cmd /c`).

---

### Configuration du tunnel distant (Tailscale & Cloudflare)

Expose uniquement le serveur MCP local (`:8767`) en HTTPS ; le tableau de bord Admin (`:8768`) reste verrouillé sur `127.0.0.1`.

1. **Installer et connecter Tailscale :**
   - **Windows :** `winget install -e --id Tailscale.Tailscale` (ou `.exe`/`.msi`), puis connectez-vous depuis la zone de notification (détecté via `PATH` ou `C:\Program Files\Tailscale\tailscale.exe`).
   - **macOS :** Installez l'app Standalone/App Store et liez la CLI (`sudo ln -s /Applications/Tailscale.app/Contents/MacOS/Tailscale /usr/local/bin/tailscale`), ou utilisez la CLI open-source via `brew install --formula tailscale && sudo brew services start tailscale && sudo tailscale up` *(le partage de fichiers/dossiers via Funnel requiert la variante open-source)*.
   - **Linux :** `curl -fsSL https://tailscale.com/install.sh | sh && sudo tailscale up` (optionnel sans root : `sudo tailscale set --operator="$USER"`).
2. **Prérequis du tailnet** (`https://login.tailscale.com/admin/`) : vérifiez que `tailscale status --json` renvoie `"BackendState": "Running"` et un `Self.DNSName` (Funnel exige v1.38.3+). Dans **DNS**, activez **MagicDNS** et **HTTPS Certificates** *(les noms apparaissent dans les journaux Certificate Transparency ; des activations répétées peuvent déclencher une limite Let's Encrypt d'environ 34 h)*. Pour `public` (Funnel), ouvrez **Access controls** -> **Funnel** -> **Add Funnel to policy** (propagation DNS jusqu'à ~10 min).
   - **Éviter que Tailscale n'affecte le Wi-Fi / DNS local (recommandé) :** Sur tous les OS, exécutez `tailscale set --accept-dns=false` (Funnel et Serve continuent de fonctionner normalement). Sous Windows, lancez aussi dans PowerShell en **Administrateur** `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` afin que le Wi-Fi/Ethernet reste prioritaire.
3. **Démarrer le tunnel** (carte **MCP Tunnel** du tableau de bord, CLI ou `POST /api/tunnel/start` avec `x-admin-token`) :
   ```powershell
   # Windows
   .\scripts\start.ps1 -Tunnel tailscale -Expose private
   .\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443
   ```
   ```bash
   # macOS / Linux (ports HTTPS autorisés : 443, 8443, 10000)
   ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
   ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
   ./target/release/gemini-omni tunnel status --json
   ./target/release/gemini-omni tunnel stop
   ```
   Clés `config.json` sous `"tunnel"` : `mode`, `target_port` (`8767`), `expose` (`private`|`public`), `https_port` (`443`|`8443`|`10000`), `force_overwrite` (`false`), `tunnel_idle_timeout_minutes` (`0`). L'URL active est enregistrée dans `public-url.txt`. Les mappings Serve/Funnel tiers ne sont jamais écrasés sans `force_overwrite` / `--tunnel-force-overwrite`, et un `Serve` privé tiers n'est jamais escaladé en `Funnel` public. Pour `public`, privilégiez un jeton `omni1.*` à courte durée de vie.
4. **Cloudflare Quick Tunnel (URL temporaire) :** installez `cloudflared` dans `PATH` puis lancez `./target/release/gemini-omni serve --tunnel cloudflare` (Windows : `.\scripts\start.ps1 -Tunnel cloudflare`).

---

### Connecter à Gemini (Add MCP Server)

1. Vérifiez que **Tailscale Funnel** est actif (`http://127.0.0.1:8768/` -> **Dashboard** -> **MCP Tunnel** avec `tailscale` + `public (Funnel)`).
2. Ouvrez **Gateway & Connect** -> onglet **Gemini (Add MCP)**, cochez **Show secrets** puis copiez l'URL HTTPS `https://<votre-pc>.ts.net/<token>/mcp` (ou faites un clic droit sur l'icône **Gemini Omni dans la zone de notification Windows** -> **Salin URL MCP Aktif**).
3. Dans **Gemini**, ouvrez les paramètres MCP / Extensions -> **Add MCP Server**, saisissez `Gemini Omni` et collez l'URL, puis enregistrez.
4. Testez dans un chat avec `@Gemini Omni` (par exemple pour vérifier les infos système ou lister les fichiers d'un projet).

### Ajouter des Skills & Plugins manuellement

- **Skill (`SKILL.md`) :** Créez `<dossier>/<nom-skill>/SKILL.md` avec un frontmatter YAML (`name`, `description`) dans `<projet>/.agents/skills/`, `~/.gemini/config/skills/`, `~/.agents/skills/` ou `~/.claude/skills/`, puis cliquez sur **Sync Skills** dans le tableau de bord (ou `gemini-omni skills sync`).
- **Plugin / Serveur MCP externe :** Utilisez le formulaire **Plugins & Tools** du tableau de bord, éditez `mcp_servers.json` (`stdio`/`http`) ou créez `~/.gemini/config/plugins/<id>/plugin.json` (avec sous-dossiers optionnels `skills/` et `rules/`), puis activez-le via le tableau de bord ou `gemini-omni plugins enable <id> --policy allow`.

---

### Options supplémentaires

<details>
<summary><strong>Multi-comptes, Tunnel distant, Démarrage auto et Options avancées</strong></summary>

- **Multi-comptes :** Ajoutez un compte via `cdp-login --account backup1 --label "Backup"` ou depuis un autre profil navigateur, puis choisissez `priority_failover`, `round_robin` ou `pinned` dans le tableau de bord.
- **Tunnel MCP distant :** Voir la section [Configuration du tunnel distant (Tailscale & Cloudflare)](#configuration-du-tunnel-distant-tailscale--cloudflare) ci-dessus.
- **Démarrage auto :** Sous Windows : `.\scripts\install-autostart.ps1 -Enable` (`-Disable` pour retirer). Sous macOS/Linux : `launchd` ou `systemd --user` avec `gemini-omni serve --data-dir /chemin/gemini-omni`.
- **Options avancées :** Flags Cargo (`--no-default-features`, `--features telegram`, `--features cdp-browser`), lancements isolés (`launch claude|agy`), jetons HMAC (`mcp-token --ttl 30m --scope readonly --json`), skills/plugins (`skills sync`, `plugins list|enable|sync`) et variables d'env (`OMNI_CDP_BROWSER_BIN`, `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS`, `GEMINI_OMNI_TELEGRAM_TOKEN`, `GEMINI_OMNI_TELEGRAM_CHATS`, `GEMINI_OMNI_LOOPBACK_UPSTREAM`).

</details>

### Dépannage

<details>
<summary><strong>Problèmes courants et solutions</strong></summary>

| Problème | OS | Solution |
| :--- | :--- | :--- |
| `error: feature edition2024 is required` | Tous | Rust est inférieur à 1.85. Lancez `rustup update stable`. |
| `linker 'link.exe' not found` | Windows | Installez Visual Studio Build Tools (**Desktop development with C++**) et rouvrez PowerShell. |
| `running scripts is disabled` | Windows | Utilisez `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1` ou `.\target\release\gemini-omni.exe serve`. |
| `HTTP 401 Unauthorized` sur `:8081` | Tous | Envoyez `Authorization: Bearer <secret-token.txt>` ou activez `"allow_unauthenticated_localhost": true` dans `config.json`. |
| `No Chrome/Brave/Edge binary found` | Tous | Installez un navigateur Chromium ou définissez `OMNI_CDP_BROWSER_BIN`. |
| Outils écran/souris/clavier bloqués | macOS | Accordez **Enregistrement de l'écran** et **Accessibilité** dans les réglages système. |
| Erreur `gtk-sys` / `libappindicator` | Linux | Installez `libgtk-3-dev libayatana-appindicator3-dev` ou compilez avec `--no-default-features --features cdp-browser`. |
| Cookies sur VPS Headless | Linux | Redirigez le port (`ssh -L 8768:127.0.0.1:8768 user@vps`) et synchronisez en local avec le `admin-token.txt` du VPS. |
| `PortCollision` / port déjà utilisé | Tous | Arrêtez l'instance active (`.\scripts\start.ps1 -Stop`) ou passez `--gateway-port`, `--mcp-port`, `--admin-port`. |
| `Tailscale binary not found` | Tous | Installez Tailscale (Windows : `winget install -e --id Tailscale.Tailscale` ; Linux : `install.sh` ; macOS : symlink vers `/usr/local/bin/tailscale` ou `brew install --formula tailscale`). |
| `BackendState` / `MagicDNS name is empty` | Tous | Exécutez `tailscale up` et activez **MagicDNS** + **HTTPS Certificates** dans **DNS** de la console Tailscale. |
| `Funnel not available` / `ConflictRefused` | Tous | Funnel exige Tailscale v1.38.3+, l'attribut `funnel` dans **Access controls** et un port `443`/`8443`/`10000` (propagation DNS ~10 min, limite Let's Encrypt ~34 h). En cas de conflit, changez de port ou utilisez `--tunnel-force-overwrite`. |
| DNS lent ou latence Wi-Fi avec Tailscale Funnel actif | Windows / Tous | Exécutez `tailscale set --accept-dns=false` (sans effet sur Funnel). Sous Windows, lancez aussi `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` dans PowerShell en Administrateur pour éviter que la métrique (`5`) de Tailscale ne détourne le DNS local. |
| `MCP server '...' initialize timed out` / `HTTP 401` | Tous | Testez la commande `stdio` seule (délai 20 s ; Windows utilise `cmd /c` pour `npx`/`npm`/`uvx`/`bunx`). `?token=` n'accepte par défaut que les jetons `omni1.*`. |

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
| `autostart` | Gère le démarrage automatique Windows avec Tailscale Funnel (`status`, `enable`, `disable`) |
| `mcp-token` | Génère un jeton HMAC TTL sans état (`omni1.*`, `full` ou `readonly`, `--ip` en option) |
| `cdp-login` | Ouvre une fenêtre Chromium isolée via CDP (`--account <id>`) |
| `connect` | Génère, écrit ou supprime les configurations client (`gemini`, `claude`, `opencode`, `codex`, `cursor` ou `all`) |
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

| Ressource | Source & Export | Cibles synchronisées |
| :--- | :--- | :--- |
| **Logo général** | [`assets/brand/logo.svg`](assets/brand/logo.svg), [`logo.png`](assets/brand/logo.png) | `web/logo.png` (128px), `web/favicon.png` (32px) |
| **Logo serveur MCP** | [`assets/brand/mcp-logo.svg`](assets/brand/mcp-logo.svg), [`mcp-logo.png`](assets/brand/mcp-logo.png) | `web/mcp-logo.png` (servi par `mcp.rs` sur `/logo.png`) |
| **Logo extension** | [`assets/brand/extension-logo.svg`](assets/brand/extension-logo.svg), [`extension-logo.png`](assets/brand/extension-logo.png) | `extension/icons/icon{16,32,48,128}.png` |
| **Bannière du dépôt** | [`assets/brand/banner.png`](assets/brand/banner.png) (1600x480) | Aperçu social GitHub et notes de version |

<p align="center">
  <img src="assets/brand/banner.png" alt="Bannière éditoriale du dépôt Gemini Omni" width="100%">
</p>

</details>

## Remerciements

Gemini Omni s'inspire de ces deux projets open source :

- [AmajinXLab/gemini-pc-agent](https://github.com/AmajinXLab/gemini-pc-agent)
- [Sophomoresty/gemini-web2api](https://github.com/Sophomoresty/gemini-web2api)

## Licence

Distribué sous [licence MIT](LICENSE).
