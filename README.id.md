<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/hero-light.svg">
    <img src="assets/readme/hero-light.svg" alt="Gemini Omni: Daemon Rust untuk gateway Gemini Web2API, server MCP PC lokal, dan Admin SPA" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="CI Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-13161D?style=flat-square" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/rust-2024-C2410C?style=flat-square" alt="Rust Edition 2024">
  <a href="https://github.com/AdikaRafi/gemini-omni/releases/latest"><img src="https://img.shields.io/github/v/release/AdikaRafi/gemini-omni?style=flat-square&color=0F766E&label=release" alt="Rilis Terbaru"></a>
  <img src="https://img.shields.io/badge/platform-windows--first-B45309?style=flat-square" alt="Windows-first">
</p>

<p align="center">
  <a href="README.md">English</a> |
  <strong>Bahasa Indonesia</strong> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.es.md">Español</a>
</p>

# Gemini Omni

**Gemini Omni** dikompilasi menjadi satu daemon Rust yang mencakup gateway Gemini Web2API multi-akun (`:8081`), server MCP PC lokal (`:8767`) dengan opsi tunnel Tailscale atau Cloudflare, Admin SPA yang tertanam langsung di dalam binary melalui `rust-embed` (`:8768`), serta pencarian `SKILL.md` berbasis SQLite FTS5.

> **Catatan Platform & Ketentuan Layanan:** Gemini Omni dikembangkan dengan prioritas **Windows-first** (`win32job`, Windows UI Automation, skrip PowerShell, dan CI Windows), sekaligus dapat dikompilasi dari source di **macOS** dan **Linux** (desktop maupun server headless) dengan fallback per OS. Gateway Web2API mengirim permintaan menggunakan cookie sesi browser; gunakan secara bertanggung jawab dan dengan risiko masing-masing terkait Ketentuan Layanan (ToS) penyedia.

## Daftar Isi

| Bagian | Isi Utama | Cocok Untuk |
| :--- | :--- | :--- |
| [Pratinjau Dashboard](#pratinjau-dashboard) | Tampilan Control Plane lokal (fokus kontrol, tanpa chat agen lokal) | Gambaran awal |
| [Kemampuan Utama](#kemampuan-utama) | 68 tool PC, pool multi-akun, Funnel, System Tray Exit, skill FTS5 | Ringkasan fitur |
| [Matriks Kompatibilitas OS](#matriks-kompatibilitas-os) | Dukungan Windows (Tier 1), macOS, Linux Desktop & VPS Headless | Cek OS |
| [Cara Tercepat: Minta AI Agent Memasangkan](#cara-tercepat-minta-ai-agent-memasangkan) | Prompt siap tempel untuk Claude Code, Cursor, OpenCode, atau Codex | Setup otomatis AI |
| [Instal Cepat (Binary Prebuilt, Tanpa Rust)](#instal-cepat-binary-prebuilt-tanpa-rust) | 1 baris PowerShell / POSIX dengan Tailscale Funnel & Auto-Startup | Setup cepat non-AI |
| [Pemasangan Manual Langkah demi Langkah](#pemasangan-manual-langkah-demi-langkah) | Unduh prebuilt manual (tanpa Rust/compile) atau build dari source | Kontrol penuh |
| [Hubungkan ke Gemini (Add MCP Server)](#hubungkan-ke-gemini-add-mcp-server) | Langkah menambahkan URL MCP Tailscale Funnel di Gemini | Pengguna Gemini |
| [Cara Menambah Skill & Plugin Manual](#cara-menambah-skill--plugin-manual) | Buat `SKILL.md`, edit `mcp_servers.json`, atau bundle `plugin.json` | Kustomisasi lanjutan |
| [Setup MCP di Gemini Omni](#setup-mcp-di-gemini-omni) | Endpoint, mode eksposur (`compact`/`curated`/`full`), dan klien AI | Claude, Codex, OpenCode, Cursor |
| [Setup Tunnel Jarak Jauh (Tailscale & Cloudflare)](#setup-tunnel-jarak-jauh-tailscale--cloudflare) | Tailscale Funnel selalu aktif (`https://*.ts.net`) & opsi Cloudflare | Akses HTTPS publik |
| [Pengaturan Tambahan (Opsional)](#pengaturan-tambahan-opsional) | Multi-akun failover, Auto-Startup OS, custom build, env vars | Pengaturan lanjutan |
| [Troubleshooting](#troubleshooting) | Solusi kendala Tailscale, Funnel, SmartScreen, dan port | Mengatasi error |
| [Layanan dan Port](#layanan-dan-port) | Peta port Gateway (`:8081`), MCP (`:8767`), dan Admin (`:8768`) | Referensi cepat |
| [Arsitektur](#arsitektur) | Diagram workspace Rust 7-crate | Kontributor |
| [Perintah CLI](#perintah-cli) | Referensi lengkap subcommand `gemini-omni` (`autostart`, `connect`, dll.) | Otomasi CLI |
| [Penggunaan API Gateway](#penggunaan-api-gateway) | Contoh panggilan OpenAI / Anthropic / Gemini API | Integrasi aplikasi |
| [Keamanan dan Pemeliharaan](#keamanan-dan-pemeliharaan) | Default fail-closed, token TTL zero-trust, dan perawatan SQLite | Audit keamanan |
| [Lisensi](#lisensi) | Detail lisensi MIT | Legal |

## Pratinjau Dashboard

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/dashboard.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/dashboard-light.png">
    <img src="assets/readme/dashboard.png" alt="Dashboard lokal Admin SPA Gemini Omni adaptif mode gelap dan terang (data demo tersanitasi)" width="100%">
  </picture>
</p>

<sub>Pratinjau adaptif gelap/terang dengan data telemetri demo tersanitasi: kartu pool multi-akun, grafik trafik 24 jam, KPI RAM/CPU/skills, dan status tunnel.</sub>

<table>
  <tr>
    <td width="50%">
      <img src="assets/readme/connect-gemini.png" alt="Panel Hubungkan Klien AI Gemini Omni dengan panduan Gemini Add MCP Server" width="100%">
      <br><sub><strong>Hubungkan Klien AI</strong>: Konfigurasi siap salin untuk Gemini Add MCP Server, Claude Code, Cursor, OpenCode, dan Codex.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/skills-fts5.png" alt="Registri Skill Gemini Omni dengan pencarian SQLite FTS5 dan filter kategori" width="100%">
      <br><sub><strong>Registri Skill (FTS5)</strong>: Pengindeksan <code>SKILL.md</code> lokal dengan pencarian full-text dan trigram cepat.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="assets/readme/plugins-mcp.png" alt="Hub Plugin MCP Gemini Omni dengan cache skema dan sesi stdio on-demand" width="100%">
      <br><sub><strong>Hub Plugin MCP</strong>: Cache skema tool di disk dengan spawn stdio on-demand dan idle reaper otomatis.</sub>
    </td>
    <td width="50%">
      <img src="assets/readme/usage-limits.png" alt="Panel Pemakaian dan Batas Kuota multi-akun Gemini Omni" width="100%">
      <br><sub><strong>Pemakaian &amp; Kuota</strong>: Pemantauan kuota multi-akun, rincian latensi, dan status failover otomatis.</sub>
    </td>
  </tr>
</table>

## Kemampuan Utama

- **Ringan & Hemat RAM Native Rust (`v0.6.4`):** Satu binary rilis `lto = "fat"` sekitar **~7,1 MB** (total paket distribusi ~7,4 MB termasuk Admin SPA, ekstensi, dan skrip), tanpa beban Electron maupun WebView2.
- **Lazy On-Demand MCP Hub & Win32 Job Object Reaper:** Menyimpan cache skema `tools/list` plugin ke `mcp_tool_cache.json` (**0 proses Node.js/Python saat idle**), hanya menyalakan plugin stdio saat tool dipanggil, dan mematikan seluruh pohon proses anak otomatis setelah idle 120 detik (`server.mcp_stdio_idle_timeout_secs`) disertai trimming working set Windows.
- **Penyimpanan Terkontrol & SQLite Self-Compacting:** Batas WAL SQLite `2 MB` (`journal_size_limit`), optimasi segmen FTS5 otomatis (`optimize`) + `VACUUM`, batas 64 entri `context_blobs`, dan batas total folder `undo/` maksimal `8 MB`.
- **Siap Pakai Sejak Boot Windows:** Auto-Startup Windows aktif secara default (bisa dimatikan dari Dashboard/CLI) dengan retry otomatis **Tailscale Funnel (`https://*.ts.net`)**, serta ikon **System Tray** native (Buka Dashboard, Salin URL MCP Aktif, dan Exit bersih).
- **Dashboard Control Plane Fokus (Tanpa Chat Agen Lokal):** Difokuskan untuk kontrol **Skill (FTS5)**, **Plugin & Policy MCP**, **Pool Multi-Akun & Kuota**, serta setup **AI Gateway** (`Gemini Add MCP Server`, Claude Code, OpenCode, Codex, Cursor).
- **68 tool PC lokal bawaan** dalam 14 kategori (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context`, dan `Skills`).
- **Default fail-closed:** Token HMAC TTL berskop (`omni1.*`), parsing `X-Forwarded-For` paling kanan khusus proxy loopback, pemblokiran direktori OS/file rahasia, antrean approval, snapshot undo, dan redaksi token `SecretScrubber`.

### Jejak Memori & Disk Terukur (v0.6.4)

| Metrik | Hasil Pengukuran | Rincian / Catatan |
| :--- | :--- | :--- |
| **RAM Daemon (Idle)** | **9,28 MB WS** (`11,23 MB` private) | Turun ke **1,57 MB WS** (`12,01 MB` private; `12,05 MB` termasuk `conhost.exe`) pasca maintenance; `0` proses Node.js/Python saat idle |
| **Paket Rilis (Dist)** | **7,41 MB** | `gemini-omni.exe` `7,09 MB` (`lto = "fat"`), `web/` `0,25 MB`, `extension/` `0,04 MB`, `scripts/` `0,03 MB` |
| **Data Runtime (Pasca Vacuum)** | **3,04 MB** | `omni.db` `2,24 MB` (`274` skill FTS5), `mcp_tool_cache.json` `0,45 MB`, `undo/` `0,23 MB`, `logs/` `0,10 MB`, `omni.db-wal` `0 MB` |
| **Total Disk Keseluruhan** | **10,45 MB** | Distribusi + data runtime aktif terukur di Windows 11 x64 |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/benchmark-ram.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/benchmark-ram-light.png">
    <img src="assets/readme/benchmark-ram.png" alt="Benchmark jejak RAM dan disk Gemini Omni v0.6.4 di Windows 11 x64" width="100%">
  </picture>
</p>

<sub>Pengukuran jejak RAM dan disk v0.6.4 di Windows 11 x64: 9,28 MB idle working set (1,57 MB pasca-trim), 0 proses Node.js/Python saat idle, dan total disk 10,45 MB.</sub>

## Matriks Kompatibilitas OS

Sebelum memasang, cek dukungan fitur pada sistem operasi yang kamu pakai berdasarkan kode sumber aktual (`Cargo.toml`, `crates/*`, dan `.github/workflows/ci.yml`):

| Sistem Operasi | Tingkat Dukungan | Fitur yang Berjalan | Catatan & Batasan Khusus OS |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Tier 1 (Utama & CI)** | Daemon penuh, seluruh 68 tool lokal, isolasi subproses `win32job`, UI Automation (`inspect_ui`, `click_element`), system tray, `cdp-login`, skrip PowerShell (`start.ps1`, `install-autostart.ps1`, `swap-restart.ps1`, `cutover-to-prod.ps1`) | Diuji otomatis di GitHub Actions (`windows-latest`). Membutuhkan Microsoft C++ Build Tools untuk linker MSVC Rust. |
| **macOS (Apple Silicon / Intel)** | **Tier 2 (Build dari Source)** | Daemon inti (`serve`), LLM Gateway (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 terbundel, `connect`, `launch`, `relay`, `mcp-token`, tunnel Tailscale/Cloudflare, `cdp-login` (deteksi otomatis Chrome/Brave/Chromium/Edge di `/Applications`) | `inspect_ui`/`click_element` (UIA) dan `win32job` khusus Windows. Skrip PowerShell tidak dipakai (jalankan binary langsung atau lewat `launchd`). Tool layar dan mouse/keyboard (`xcap`/`enigo`) butuh izin Screen Recording dan Accessibility di macOS. `open_application` memanggil `xdg-open` di non-Windows. |
| **Linux Desktop (X11 / Wayland)** | **Tier 2 (Build dari Source)** | Daemon inti, LLM Gateway, MCP, Admin SPA, SQLite FTS5 terbundel, `cdp-login` (deteksi otomatis `/usr/bin/google-chrome`, `brave-browser`, `chromium`), `open_application` (`xdg-open`), pemantauan RSS `/proc/self/statm` | `inspect_ui`/`click_element` (UIA) dan `win32job` khusus Windows. Kompilasi dengan fitur default `tray` memerlukan paket development GTK3 dan AppIndicator. |
| **Linux Headless / VPS (Ubuntu, Debian, Fedora, Arch)** | **Tier 2 (Build Minimal)** | LLM Gateway (`:8081`), MCP (`:8767`), Admin SPA (`:8768`), SQLite FTS5 terbundel, `mcp-token`, tunnel Tailscale/Cloudflare, opsional `telegram` | Kompilasi dengan `--no-default-features` agar tidak menarik `tray-icon` dan dependensi GUI. Sinkronisasi cookie Google bisa dilakukan lewat SSH port forwarding ke `127.0.0.1:8768` atau impor JSON dari ekstensi. |

> **Syarat browser untuk ekstensi cookie sync:** Folder `extension/` adalah ekstensi Manifest V3 untuk browser berbasis Chromium (Google Chrome, Brave, Microsoft Edge, Arc, Vivaldi, Chromium).

---

## Panduan Pemasangan (Dari 0)

Kamu **tidak perlu** pengalaman Rust atau server untuk memasang Gemini Omni. Jika **GitHub Release prebuilt** sudah dipublikasikan, instalasi hanya butuh sekitar **~10 MB** **tanpa install Rust atau compiler C++**. Build dari source (opsi fallback jika belum ada binary sesuai OS kamu) memakan sekitar **10 sampai 15 menit** dan ruang sekitar **5 sampai 12 GB** di Windows (mayoritas untuk Rust dan Visual Studio Build Tools).

### Cara Tercepat: Minta AI Agent Memasangkan

Kalau kamu sudah memakai AI coding agent (seperti **Claude Code**, **Cursor**, **Antigravity**, **OpenCode**, atau **Codex**), cukup salin dan tempel prompt di bawah ini ke chat agent kamu. Agent akan memprioritaskan **binary prebuilt (tanpa Rust)**, baru *fallback* ke build dari source bila memang belum tersedia, menyalakan daemon, lalu berhenti saat waktunya kamu login ke Google.

```text
Tolong pasangkan dan siapkan Gemini Omni (https://github.com/AdikaRafi/gemini-omni) di komputer saya.

Ikuti langkah berikut dan jelaskan dengan bahasa yang mudah dimengerti:
1. Deteksi sistem operasi saya (Windows, macOS, Linux Desktop, atau VPS Linux tanpa GUI) dan arsitektur CPU.
2. **Prioritaskan binary prebuilt terlebih dahulu (tanpa Rust atau C++ Build Tools, ~10 MB):**
   - Gunakan URL unduh langsung di https://github.com/AdikaRafi/gemini-omni/releases/latest (menghindari *rate limit* `api.github.com`) dan verifikasi SHA256 memakai `SHA256SUMS.txt`.
   - Windows (x86_64): jalankan `irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex` (default terpasang di `%LOCALAPPDATA%\GeminiOmni`).
   - macOS (arm64/x86_64) atau Linux (x86_64): jalankan `curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh` (untuk VPS Linux headless, pipe ke `| GEMINI_OMNI_HEADLESS=1 sh`; default di `~/.local/share/gemini-omni`). Di macOS, hapus atribut karantina Gatekeeper (`xattr -d com.apple.quarantine`) bila diperlukan.
   - Jika binary prebuilt berhasil dipasang, lewati Langkah 3.
3. **Fallback (build dari source HANYA jika belum ada release prebuilt yang cocok, mis. HTTP 404, atau jika saya memang minta compile dari source):**
   - Cek/pasang Git, Rust/Cargo stable terbaru (`tray-icon 0.28` butuh Rust 1.92+ untuk build desktop default; minimum edition2024 adalah 1.85+), dan compiler C/C++:
     - Windows: Microsoft Visual Studio C++ Build Tools (workload "Desktop development with C++").
     - macOS: Xcode Command Line Tools (`xcode-select --install`).
     - Linux: `git`, `build-essential`, `pkg-config`, `libclang-dev`, `libxcb1-dev`, `libxrandr-dev`, `libdbus-1-dev`, `libpipewire-0.3-dev`, `libwayland-dev`, `libegl-dev`, `libgbm-dev`, `libxdo-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`.
   - Minta izin saya dulu sebelum menjalankan perintah yang butuh akses admin/sudo.
   - Clone `https://github.com/AdikaRafi/gemini-omni.git` ke folder yang rapi (sebutkan path-nya), lalu jalankan `cargo build --release` (atau `cargo build --release --no-default-features` untuk VPS Linux headless).
4. Jalankan daemon Gemini Omni jika belum aktif:
   - Windows: `.\scripts\start.ps1` (gunakan `-ExecutionPolicy Bypass` bila skrip diblokir; skrip ini otomatis mendeteksi `gemini-omni.exe` prebuilt maupun `target\release\gemini-omni.exe`).
   - macOS / Linux: jalankan `<binary> serve --data-dir <install_dir>` di latar belakang (atau beri tahu perintah terminal yang harus tetap terbuka).
5. `cd` ke folder instalasi (`%LOCALAPPDATA%\GeminiOmni`, `~/.local/share/gemini-omni`, atau folder repo hasil clone), tunggu hingga port 8081, 8767, dan 8768 merespons, lalu jalankan `<binary> status --json` dan `<binary> doctor --json` dari folder tersebut (agar `doctor` memeriksa `omni.db` yang aktif).
6. Berhenti sebentar dan pandu saya cara menghubungkan akun Google Gemini (load unpacked `<install_dir>/extension/` di Chrome/Brave/Edge, atau jalankan `<binary> cdp-login --account main --label "Primary"` di dalam `<install_dir>`). JANGAN membaca, mencetak, atau mengirim isi `admin-token.txt` atau `secret-token.txt` ke mana pun di luar komputer saya.
7. Pastikan **Tailscale + Funnel** terpasang dan aktif (`tailscale status --json`, pandu saya klik **Log in** dan nyalakan Funnel di Tailscale Admin Console bila diminta). Agar Tailscale tidak melambatkan atau mengambil alih Wi-Fi/DNS lokal (tanpa mengganggu Funnel), jalankan `tailscale set --accept-dns=false`; di Windows, minta izin dulu sebelum menjalankan PowerShell Administrator untuk menaikkan `InterfaceMetric` adapter `Tailscale` ke `100` (IPv4 & IPv6) lalu jalankan `ipconfig /flushdns`. Pastikan **Auto-Startup Windows** (`scripts\install-autostart.ps1 -Enable`, default ON) dan ikon **System Tray** aktif.
8. Setelah akun terhubung, jalankan `<binary> models sync` di dalam `<install_dir>` (atau sertakan `--data-dir <install_dir>`) lalu bantu saya langkah berikutnya:
   - Tampilkan panduan URL **Gemini (Add MCP Server)** (`<binary> connect gemini`, rahasiakan token kecuali saya minta) agar saya bisa menambahkan Gemini Omni di Gemini.
   - Hubungkan klien AI (`connect claude|cursor|opencode|codex|all --write`).
   - Atur mode eksposur MCP (`compact` / `curated` / `full`) atau tambahkan skill manual (`SKILL.md`) dan server MCP eksternal / plugin (`mcp_servers.json` atau `plugins enable`).
```

### Instal Cepat (Binary Prebuilt, Tanpa Rust)

> Memerlukan [GitHub Release](https://github.com/AdikaRafi/gemini-omni/releases) yang sudah dipublikasikan (tag `v*` dari `.github/workflows/release.yml`). Jika belum ada release, installer akan memberi tahu dan mengarahkan ke build dari source di bawah.

**Windows 10/11 (`x86_64`, PowerShell):**
```powershell
irm https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.ps1 | iex
```

Apa yang dilakukan `install.ps1` secara otomatis dalam 5 langkah jelas (tanpa ribet dan minim error):
1. Mengunduh arsip rilis Windows terbaru dan memverifikasi checksum `SHA256SUMS.txt`.
2. Menghentikan instance lama dengan bersih sebelum ekstrak (mencegah error file-lock) sambil mempertahankan `omni.db`, `config.json`, dan file token lama.
3. Mengecek **Tailscale** dan membantu instalasi otomatis lewat `winget` bila belum terpasang, lalu mengecek status login untuk **Tailscale Funnel** (`https://*.ts.net`).
4. Mengaktifkan **Auto-Startup Windows (default ON)** lewat `scripts\install-autostart.ps1 -Enable` agar Gemini Omni + Tailscale Funnel otomatis menyala setiap Windows boot (bisa dimatikan kapan saja dari Dashboard atau lewati dengan `$env:GEMINI_OMNI_NO_AUTOSTART="1"`).
5. Menjalankan Gemini Omni di latar belakang dengan ikon **Windows System Tray** (klik kanan ikon Gemini Omni di tray / hidden icons untuk **Buka Dashboard**, **Salin URL MCP Aktif**, atau **Exit / Hentikan Gemini Omni**) dan mencetak URL Dashboard, Gateway, MCP Lokal, serta MCP Funnel.

**macOS (`arm64` / `x86_64`) & Linux (`x86_64`):**
```bash
curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | sh
# VPS Linux headless (terdeteksi otomatis tanpa DISPLAY/WAYLAND_DISPLAY, atau paksa langsung):
curl -fsSL https://raw.githubusercontent.com/AdikaRafi/gemini-omni/main/scripts/install.sh | GEMINI_OMNI_HEADLESS=1 sh
```

Kedua installer dapat dikustom lewat `GEMINI_OMNI_INSTALL_DIR`, `GEMINI_OMNI_VERSION`, `GEMINI_OMNI_NO_START=1`, `GEMINI_OMNI_NO_AUTOSTART=1` (Windows), atau `GEMINI_OMNI_SKIP_TAILSCALE=1`. Binary yang belum di-*sign* mungkin memicu peringatan awal Windows SmartScreen (karantina macOS dibersihkan oleh `install.sh`).

---

### Pemasangan Manual Langkah demi Langkah

Ada dua jalur pemasangan manual: **Opsi A (Unduh Prebuilt, tanpa Rust dan tanpa compile)** yang paling disarankan untuk pemakaian langsung, serta **Opsi B (Build dari Source)** bagi developer atau arsitektur CPU yang belum punya binary prebuilt.

**Apa itu terminal?**
- **Windows:** Tekan tombol `Win`, ketik `PowerShell`, lalu klik **Windows PowerShell** (atau **Terminal**).
- **macOS:** Tekan `Cmd + Space`, ketik `Terminal`, lalu tekan `Enter`.
- **Linux:** Buka **Terminal** dari menu aplikasi (atau tekan `Ctrl + Alt + T`).

#### Opsi A: Pasang Manual Tanpa Rust & Tanpa Compile (Direkomendasikan)

Kamu **tidak perlu** mengunduh Git, Rust, Cargo, ataupun Visual Studio Build Tools. Cukup unduh arsip siap pakai (~3,3 sampai 4,3 MB terkompresi) lalu ekstrak:

1. **Unduh arsip yang sesuai OS** dari halaman [GitHub Release Terbaru](https://github.com/AdikaRafi/gemini-omni/releases/latest) (opsional: unduh `SHA256SUMS.txt` untuk cek checksum):

   | OS & Arsitektur | File Release yang Diunduh |
   | :--- | :--- |
   | **Windows 10/11 (`x86_64`)** | `gemini-omni-windows-x86_64.zip` |
   | **macOS Apple Silicon (`arm64`)** | `gemini-omni-macos-aarch64.tar.gz` |
   | **macOS Intel (`x86_64`)** | `gemini-omni-macos-x86_64.tar.gz` |
   | **Linux Desktop (`x86_64`)** | `gemini-omni-linux-x86_64.tar.gz` |
   | **Linux Headless / VPS (`x86_64`)** | `gemini-omni-linux-x86_64-headless.tar.gz` |

2. **Ekstrak file arsip** ke folder permanen (misalnya `C:\GeminiOmni` di Windows atau `~/gemini-omni` di macOS/Linux). Di dalamnya sudah tersedia `gemini-omni.exe` (atau `gemini-omni`), folder `extension/`, dan `scripts/`.
3. **Buka izin file lalu langsung jalankan:**
   - **Windows (PowerShell di dalam folder hasil ekstrak):**
     ```powershell
     # Hapus tanda blokir file unduhan Windows (menghindari error skrip/SmartScreen)
     Get-ChildItem -Recurse -File | Unblock-File

     # (Opsional) Pasang Tailscale untuk HTTPS Funnel Gemini bila belum terpasang
     winget install --id Tailscale.Tailscale -e --source winget
     # Disarankan: cegah Tailscale mengambil alih DNS lokal (tidak mengganggu Funnel)
     tailscale set --accept-dns=false

     # Aktifkan Auto-Startup Windows (default ON: Gemini Omni + Tailscale Funnel menyala tiap boot)
     .\scripts\install-autostart.ps1 -Enable

     # Jalankan Gemini Omni di latar belakang (ikon System Tray langsung muncul)
     .\scripts\start.ps1
     ```
     *(Jika Windows SmartScreen muncul saat pertama kali dijalankan karena binary belum di-sign, klik **More info -> Run anyway**. Bila browsing/DNS terasa lambat di Windows saat Tailscale menyala, jalankan juga `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4,IPv6 -InterfaceMetric 100; ipconfig /flushdns` di PowerShell **Administrator** agar Wi-Fi/Ethernet tetap diprioritaskan.)*
   - **macOS (Terminal di dalam folder hasil ekstrak):**
     ```bash
     xattr -d com.apple.quarantine ./gemini-omni 2>/dev/null || true
     chmod +x ./gemini-omni
     ./gemini-omni serve --data-dir .
     ```
   - **Linux (Terminal di dalam folder hasil ekstrak):**
     ```bash
     chmod +x ./gemini-omni
     ./gemini-omni serve --data-dir .
     ```
4. **Lewati Opsi B (Langkah 1 dan 2) di bawah**, lalu langsung lanjut ke [Langkah 4: Hubungkan Akun Google Gemini Kamu](#langkah-4-hubungkan-akun-google-gemini-kamu). *(Di contoh perintah berikutnya yang menulis `./target/release/gemini-omni`, cukup ganti dengan `.\gemini-omni.exe` di Windows atau `./gemini-omni` di macOS/Linux.)*

---

#### Opsi B: Build dari Source (Opsional, untuk Developer atau Arsitektur Kustom)

Gunakan Langkah 1 dan 2 hanya jika kamu ingin mengompilasi sendiri dari source code atau memakai arsitektur CPU yang belum tersedia di rilis prebuilt.

#### Langkah 1: Pasang Alat Dasar (Pilih OS Kamu)

Gemini Omni memakai **Rust Edition 2024**, jadi dibutuhkan **Git**, **compiler C/C++**, dan **Rust 1.85 atau lebih baru**.

<details>
<summary><strong>Windows 10 / 11 (Alat Build dari Source)</strong></summary>

1. Buka **PowerShell**, lalu jalankan dua perintah ini satu per satu (tunggu sampai selesai):
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
   *(Kalau muncul pertanyaan opsi saat memasang Rustup, langsung tekan `Enter` untuk pilihan default.)*
2. Pasang **Microsoft C++ Build Tools** (wajib agar Rust bisa membuat file `.exe` di Windows):
   - **Cara mudah (tampilan installer):** Unduh [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), jalankan installer, centang **Desktop development with C++**, lalu klik **Install**.
   - **Cara cepat lewat perintah:**
     ```powershell
     winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```
3. **Tutup lalu buka kembali PowerShell** agar alat baru terbaca, kemudian cek versinya:
   ```powershell
   git --version
   rustc --version
   cargo --version
   ```
   Pastikan `rustc --version` menampilkan `1.85.0` atau lebih tinggi. Jika masih versi lama, jalankan `rustup update stable`.

</details>

<details>
<summary><strong>macOS (Apple Silicon &amp; Intel)</strong></summary>

1. Buka **Terminal**, lalu pasang **Xcode Command Line Tools** (sudah termasuk `git` dan compiler):
   ```bash
   xcode-select --install
   ```
   Klik **Install** di jendela pop-up dan tunggu hingga selesai.
2. Pasang **Rust** lewat `rustup`:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
   *(Tekan `Enter` saat diminta memilih opsi default.)*
3. Cek versinya (`rustc` minimal `1.85.0`):
   ```bash
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>Linux Desktop (Ubuntu/Debian, Fedora, Arch)</strong></summary>

1. Buka **Terminal**, lalu pasang Git, compiler C, `pkg-config`, dan library system tray:
   ```bash
   # Ubuntu / Debian
   sudo apt update
   sudo apt install -y git build-essential pkg-config libclang-dev libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev libwayland-dev libegl-dev libgbm-dev libxdo-dev libgtk-3-dev libayatana-appindicator3-dev

   # Fedora
   sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel

   # Arch Linux
   sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool
   ```
2. Pasang **Rust**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
3. Cek versinya (`rustc` minimal `1.85.0`):
   ```bash
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>Linux Headless / VPS (Tanpa Desktop GUI)</strong></summary>

1. Cukup pasang Git dan compiler C (SQLite sudah tertanam di dalam Gemini Omni):
   ```bash
   # Ubuntu / Debian
   sudo apt update && sudo apt install -y git build-essential

   # Fedora
   sudo dnf install -y git gcc

   # Arch Linux
   sudo pacman -S --needed git base-devel
   ```
2. Pasang **Rust**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
   Di Langkah 2 nanti, pakai flag `--no-default-features` agar dependency GUI desktop dilewati.

</details>

#### Langkah 2: Unduh dan Build Gemini Omni

Jalankan perintah berikut di terminal. Build pertama akan mengunduh dependency dan mengompilasi 7 crate Rust plus dashboard bawaan. Proses ini biasanya memakan waktu **2 sampai 5 menit**; munculnya banyak tulisan `Compiling ...` itu normal.

**Windows (PowerShell):**
```powershell
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```
Hasil file: `.\target\release\gemini-omni.exe`

**macOS / Linux Desktop:**
```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```
Hasil file: `./target/release/gemini-omni`

**Linux Headless / VPS (build minimal):**
```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release --no-default-features
```
Hasil file: `./target/release/gemini-omni`

#### Langkah 3: Pasang Tailscale (Funnel) & Jalankan Gemini Omni

Agar **Gemini** atau klien AI jarak jauh bisa mengakses PC kamu lewat URL HTTPS permanen, pasang dan login ke **Tailscale** dulu (sudah otomatis jika kamu memakai `scripts/install.ps1`):

```powershell
# Windows: pasang Tailscale bila belum ada, lalu buka Tailscale di tray -> klik Log in
winget install --id Tailscale.Tailscale -e --source winget

# Aktifkan Auto-Startup Windows (default ON: Gemini Omni + Tailscale Funnel menyala tiap boot)
.\scripts\install-autostart.ps1 -Enable

# Jalankan Gemini Omni di latar belakang (Tailscale Funnel aktif secara default)
.\scripts\start.ps1

# Cek status jalan, pemakaian RAM, dan URL Funnel aktif
.\scripts\start.ps1 -Status

# Hentikan kapan saja (atau klik kanan ikon Gemini Omni di System Tray Windows -> Exit)
.\scripts\start.ps1 -Stop
```
> **Catatan:** Jika Windows memblokir eksekusi skrip `.ps1`, jalankan perintah ini:
> `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`

**macOS / Linux (atau uji langsung di terminal Windows):**
```bash
# Arsip prebuilt: jalankan ./gemini-omni serve (build source: ./target/release/gemini-omni serve)
# Biarkan jendela terminal ini terbuka selama dipakai (Ctrl+C untuk berhenti)
./gemini-omni serve
```

Saat pertama kali jalan, Gemini Omni otomatis membuat 4 file di dalam folder `gemini-omni`:

| File | Fungsi (Bahasa Sederhana) | Boleh Dibagikan? |
| :--- | :--- | :--- |
| `config.json` | Pengaturan port, routing, keamanan, dan tunnel | Tidak (konfigurasi lokal) |
| `omni.db` | Database lokal berisi akun, daftar model, dan indeks pencarian skill | **Tidak (pribadi)** |
| `admin-token.txt` | Kata sandi untuk masuk ke dashboard (`http://127.0.0.1:8768/`) dan ekstensi | **Jangan dibagikan** |
| `secret-token.txt` | Kata sandi agar aplikasi AI bisa mengakses gateway (`:8081`) dan MCP (`:8767`) | **Jangan dibagikan** |

#### Langkah 4: Hubungkan Akun Google Gemini Kamu

Gemini Omni butuh minimal 1 akun Google Gemini yang sudah login. Pilih salah satu cara yang paling nyaman.

**Cara A: Ekstensi Browser (Paling Mudah untuk Pemula)**
1. Buka Chrome (`chrome://extensions`), Brave (`brave://extensions`), atau Edge (`edge://extensions`).
2. Aktifkan sakelar **Developer mode** / **Mode pengembang** di pojok kanan atas.
3. Klik **Load unpacked** (Muat yang belum dipaketkan), lalu pilih folder `extension` di dalam folder `gemini-omni`.
4. Buka [https://gemini.google.com/app](https://gemini.google.com/app) dan login ke akun Google kamu.
5. Klik ikon **Gemini Omni Cookie Sync** di toolbar browser.
6. Buka file `admin-token.txt` di folder `gemini-omni`, salin seluruh isinya, lalu tempel ke kolom **Admin Token** pada pop-up ekstensi.
7. Opsional: isi label akun (misalnya `Utama`), lalu klik **Sync to Gemini Omni**. Tunggu sampai muncul status berhasil.

**Cara B: Login Lewat Perintah CLI (Tanpa Ekstensi)**
Pastikan Chrome, Brave, Edge, atau Chromium terpasang di komputer kamu:
```powershell
# Windows
.\target\release\gemini-omni.exe cdp-login --account main --label "Primary"
```
```bash
# macOS / Linux
./target/release/gemini-omni cdp-login --account main --label "Primary"
```
Jendela browser terpisah akan membuka Google Gemini. Login seperti biasa; Gemini Omni otomatis menyimpan sesi dan menutup jendelanya saat selesai.

#### Langkah 5: Buka Dashboard dan Pastikan Berjalan Lancar

1. Buka [http://127.0.0.1:8768/](http://127.0.0.1:8768/) di browser.
2. Tempel isi `admin-token.txt` untuk masuk. Kamu akan melihat akun Google yang sudah terhubung dan metrik sistem.
3. Jalankan perintah pengecekan di terminal (di Windows, ganti `./target/release/gemini-omni` dengan `.\target\release\gemini-omni.exe`):
   ```bash
   ./target/release/gemini-omni status --json
   ./target/release/gemini-omni doctor --json
   ./target/release/gemini-omni models sync
   ```
   Uji kirim pesan chat langsung (opsional):
   ```bash
   ./target/release/gemini-omni doctor --live-probe
   ```

#### Langkah 6: Hubungkan Aplikasi AI Kamu (Gemini, Claude Code, OpenCode, Codex, Cursor)

Buka **Admin Control Plane** di `http://127.0.0.1:8768/` -> **Gateway & Connect** (atau gunakan CLI di bawah). Fitur chat agen lokal sengaja dihapus dari dashboard agar tampilannya fokus ke kontrol **Skill**, **Plugin/MCP**, **Tunnel/Autostart**, dan **AI Gateway**.

```bash
# Lihat pratinjau konfigurasi Gemini, Claude Code, OpenCode, Codex, dan Cursor (aman, secret disembunyikan)
./target/release/gemini-omni connect all

# Tampilkan panduan dan URL Gemini Add MCP Server
./target/release/gemini-omni connect gemini --show-secrets

# Tulis otomatis untuk satu klien (pilih: claude | cursor | opencode | codex | all)
./target/release/gemini-omni connect claude --write
./target/release/gemini-omni connect cursor --write
./target/release/gemini-omni connect opencode --write
./target/release/gemini-omni connect codex --write

# Hapus kembali konfigurasi Gemini Omni jika ingin batal
./target/release/gemini-omni connect claude --remove
```

*(Kalau tidak ingin mengubah config global, gunakan sesi terisolasi lewat `launch claude` atau `launch agy`.)*

---

### Hubungkan ke Gemini (Add MCP Server)

Ikuti langkah ini untuk mendaftarkan server MCP Gemini Omni ke menu **Add MCP Server** di Gemini:

1. **Pastikan Tailscale Funnel aktif:**
   - Buka `http://127.0.0.1:8768/` -> **Dasbor** -> panel **Tunnel MCP**.
   - Pastikan **Mode Tunnel** bernilai `tailscale` dan **Eksposur Tailscale** bernilai `public (Funnel - internet)` (default sejak `v0.6.3`), lalu klik **Buka Tunnel MCP** jika belum aktif.
   - Jika Tailscale memberi tahu Funnel belum diaktifkan di tailnet kamu, buka tautan aktivasi di Tailscale Admin Console, klik **Enable Funnel** sekali, lalu ulangi.
2. **Salin URL MCP HTTPS kamu:**
   - Buka tab **Gateway & Connect** -> pilih tab **Gemini (Add MCP)**, centang **Tampilkan secret**, lalu salin **URL MCP Server Langsung** (`https://<nama-pc>.ts.net/<token>/mcp`).
   - *(Tips: kamu juga bisa klik kanan **ikon Gemini Omni di System Tray Windows** -> pilih **Salin URL MCP Aktif**, atau buat token berbatas waktu lewat `gemini-omni mcp-token --ttl 2h --scope full --json`.)*
3. **Tambahkan server di Gemini:**
   - Buka Gemini -> masuk ke pengaturan **MCP / Tools / Extensions** -> klik **Add MCP Server**.
   - **Server Name:** `Gemini Omni`
   - **Server URL:** tempel `https://<nama-pc>.ts.net/<token>/mcp` (atau gunakan `https://<nama-pc>.ts.net/mcp` dengan header `Authorization: Bearer <token>` bila klien mendukung custom header).
   - Klik **Save / Connect**.
4. **Uji koneksi:**
   - Buka chat baru lalu panggil `@Gemini Omni` (misalnya: *"Cek info sistem PC ini dan lihat isi folder proyek"*). Gemini akan menemukan 9 meta-tool ringkas (`omni_discover_tools`, `omni_call_readonly`, `omni_batch_read`, `omni_call_tool`, `omni_run_pipeline`, `omni_job_start`, `omni_job_status`, `omni_ctx_query`, `omni_skills_router`).

---

### Cara Menambah Skill & Plugin Manual

#### 1. Menambah Skill Manual (`SKILL.md`)

Gemini Omni memindai dan mengindeks file `SKILL.md` ke SQLite FTS5 dari folder berikut secara otomatis:

| Lokasi Folder | Scope | Trust Tier |
| :--- | :--- | :--- |
| `<proyek>/.agents/skills/<nama-skill>/SKILL.md` atau `.agent/skills/<nama-skill>/SKILL.md` | Workspace | `trusted` |
| `~/.gemini/config/skills/<nama-skill>/SKILL.md` | Global Gemini | `sandboxed` |
| `~/.agents/skills/<nama-skill>/SKILL.md` | Global Agents | `sandboxed` |
| `~/.claude/skills/<nama-skill>/SKILL.md` | Global Claude | `sandboxed` |
| Path kustom di `config.json` -> `skills.extra_roots[]` | Kustom | `sandboxed` |

1. Buat folder baru dan isi dengan `SKILL.md` berformat frontmatter YAML:
   ```markdown
   ---
   name: my-custom-skill
   description: Ringkasan singkat kapan klien AI perlu memuat skill ini.
   ---

   # My Custom Skill

   1. Periksa struktur proyek sebelum mengubah kode.
   2. Jalankan test setelah setiap perubahan dan laporkan hasilnya.
   ```
   *(Opsional: taruh dokumen tambahan atau skrip pendukung di subfolder `references/` atau `scripts/` di sebelah `SKILL.md`.)*
2. Sinkronkan ulang dari **Dashboard -> Skill (FTS5) -> Sinkronkan Skill** atau lewat CLI:
   ```bash
   ./target/release/gemini-omni skills sync
   ./target/release/gemini-omni skills search "my-custom-skill"
   ```

#### 2. Menambah Plugin atau Server MCP Eksternal Manual

Pilih cara yang paling sesuai dengan kebutuhan kamu:

- **Cara A (Form Dashboard):** Buka `http://127.0.0.1:8768/` -> **Plugin & Tool** -> buka bagian **Tambah atau Kelola Server MCP Custom**, pilih `stdio` atau `http`, isi Command/URL serta argumen opsional, lalu simpan. Gemini Omni otomatis menulis `mcp_servers.json` secara atomik dan memuat ulang registry tool.
- **Cara B (Edit `mcp_servers.json` langsung):** Tambahkan entri baru ke `mcp_servers.json` di folder data Gemini Omni (mendukung `stdio` dan `http`; di Windows perintah `npx`/`uvx`/`.cmd` otomatis dibungkus `cmd /c`), lalu klik **Sinkronkan Semua Plugin** atau jalankan `gemini-omni plugins sync`.
- **Cara C (Buat Folder Bundle Plugin):** Buat `~/.gemini/config/plugins/<id-plugin>/plugin.json` (bisa disertai subfolder opsional `skills/` dan `rules/`):
  ```json
  {
    "name": "my-team-plugin",
    "displayName": "My Team Plugin",
    "description": "Custom MCP tools, skills, dan aturan workspace",
    "mcpServers": {
      "team-mcp": {
        "command": "npx",
        "args": ["-y", "@org/team-mcp"]
      }
    }
  }
  ```
  Lalu aktifkan dengan policy keamanan (`allow`, `ask`, atau `deny`) lewat Dashboard atau CLI:
  ```bash
  ./target/release/gemini-omni plugins list --json
  ./target/release/gemini-omni plugins enable my-team-plugin --policy allow
  ./target/release/gemini-omni plugins sync --json
  ```

---

### Setup MCP di Gemini Omni

Gemini Omni bekerja sebagai **dua peran sekaligus**: MCP **server** (menyediakan tool PC, skill, dan plugin ke klien AI di `:8767`) dan MCP **hub** (memasukkan server MCP eksternal `stdio` / `http` serta plugin ke dalam Gemini Omni).

#### A. Membuka Server MCP Gemini Omni ke Klien AI (`:8767`)

| Endpoint | Metode / Autentikasi | Fungsi |
| :--- | :--- | :--- |
| `http://127.0.0.1:8767/{token}/mcp` | Path token | Streamable HTTP (default untuk sebagian besar klien) |
| `http://127.0.0.1:8767/mcp` | `Authorization: Bearer <token>` atau `X-Api-Key: <token>` | Streamable HTTP tanpa menaruh token di URL |
| `http://127.0.0.1:8767/{token}/sse` | Path token (pesan ke `/{token}/messages/`) | Transport SSE (klien lama; tersedia juga `/sse` + `/messages/` dengan header auth) |
| `http://127.0.0.1:8767/health` | Minimal tanpa auth (detail lengkap dengan auth) | Status kesiapan, jumlah tool, dan status tunnel |

- **Query string (`?token=` / `?access_token=`):** Secara default hanya menerima **token TTL HMAC `omni1.*`** (`server.mcp_allow_legacy_query_master_token: false`).
- **Hubungkan otomatis klien populer:** Gunakan Langkah 6 di atas (`gemini-omni connect claude|cursor|opencode|codex|all --write`).
- **Konfigurasi manual untuk klien MCP lain** (ganti `<token>` dengan isi `secret-token.txt` untuk lokal, atau token `omni1.*` untuk akses jarak jauh/read-only):
  ```json
  {
    "mcpServers": {
      "gemini-omni": {
        "type": "http",
        "url": "http://127.0.0.1:8767/mcp",
        "headers": {
          "Authorization": "Bearer <token>"
        }
      }
    }
  }
  ```
- **Buat token berumur pendek (disarankan untuk klien jarak jauh / bersama):**
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ./target/release/gemini-omni mcp-token --ttl 2h --scope full --ip 203.0.113.10 --json
  ```

#### B. Pilih Mode Eksposur MCP

Atur `server.mcp_exposure_mode` di `config.json`, ubah dropdown di **Dashboard Admin** (`http://127.0.0.1:8768/`) -> **Plugin & Tool** -> **Kebijakan Tool**, atau panggil `PUT /api/mcp/exposure-mode` (header `x-admin-token: <admin-token.txt>`):

| Mode | Tool yang Ditampilkan di `tools/list` | Cocok Untuk |
| :--- | :--- | :--- |
| `compact` *(default)* | **9 meta-tool** (`omni_discover_tools`, `omni_call_readonly`, `omni_batch_read`, `omni_call_tool`, `omni_run_pipeline`, `omni_job_start`, `omni_job_status`, `omni_ctx_query`, `omni_skills_router`) | Hemat token saat ratusan plugin/tool aktif |
| `curated` | 9 meta-tool + hingga **15 tool inti** (`get_system_info`, `read_file`, `write_file`, `edit_file`, `list_directory`, `search_files`, `run_command`, `git_status`, `git_diff`, `git_log`, `list_processes`, `list_windows`, `take_screenshot`, `memory_read`, `memory_write`) | Pemanggilan langsung tanpa membebani konteks |
| `full` | 9 meta-tool + semua tool yang diizinkan kebijakan | Klien yang butuh seluruh skema tool secara langsung |

```bash
curl -X PUT http://127.0.0.1:8768/api/mcp/exposure-mode \
  -H "x-admin-token: $(cat admin-token.txt)" \
  -H "Content-Type: application/json" \
  -d '{"mode":"compact"}'
```

Opsi tambahan `server` di `config.json`: `mcp_always_allow_hints` (default `false`), `mcp_allow_legacy_query_master_token` (default `false`), dan `mcp_allowed_origins` (default `[]`; origin loopback dan `public_url` tunnel aktif otomatis diizinkan untuk request browser).

#### C. Tambah Server MCP Eksternal & Plugin ke Dalam Gemini Omni

Tool impor akan didaftarkan dengan awalan `<server_id>__<tool_name>` dan bisa dicari lewat `omni_discover_tools` (atau langsung muncul di mode `full` bila diizinkan kebijakan). Deteksi *read-only* bersifat konservatif kecuali server sumber mengirim `annotations.readOnlyHint`.

1. **Lewat Dashboard Admin (paling mudah):** Buka `http://127.0.0.1:8768/` -> **Plugin & Tool**:
   - Plugin terdeteksi otomatis (**REA**, **`rust-anything`**, **AGY**, **Claude**) tampil di **Plugin Terdeteksi**: klik **Aktifkan** (`allow`) atau **Aktifkan (Ask)** (`ask`), lalu **Sinkronkan Semua Plugin**.
   - Server custom: buka **Tambah atau Kelola Server MCP Custom**, isi **ID Server**, **Transport** (`stdio` atau `http`), **Command / URL**, dan **Args** (pisahkan dengan spasi, opsional), lalu klik **Tambah Server MCP**.
2. **Lewat `mcp_servers.json` (di folder data):** Edit langsung jika butuh `headers`, `env`, atau `cwd`, lalu sinkronkan lewat CLI atau restart daemon:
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
       },
       {
         "id": "remote-mcp",
         "name": "remote-mcp",
         "transport": "http",
         "command": "",
         "args": [],
         "url": "https://example.com/mcp",
         "headers": {
           "Authorization": "Bearer <token-server-eksternal>"
         },
         "env": {},
         "cwd": null,
         "enabled": true
       }
     ]
   }
   ```
   *(Di Windows, perintah `npx`, `npm`, `uvx`, `bunx`, `.cmd`, dan `.bat` otomatis dijalankan lewat `cmd /c`. Server HTTP boleh merespons JSON maupun baris SSE `data:`.)*
3. **Lewat CLI atau Admin API:**
   ```bash
   ./target/release/gemini-omni plugins list --json
   ./target/release/gemini-omni plugins enable <plugin-id> --policy allow
   ./target/release/gemini-omni plugins disable <plugin-id>
   ./target/release/gemini-omni plugins sync --json
   ```
   Endpoint Admin API (dengan header `x-admin-token`): `GET /api/mcp-servers`, `POST /api/mcp-servers` (JSON satu objek seperti di `servers[]`; disimpan atomik lalu memanggil `sync_registry`), dan `DELETE /api/mcp-servers/{id}`.

---

### Setup Tunnel Jarak Jauh (Tailscale & Cloudflare)

Buka akses server MCP lokal (`:8767`) lewat HTTPS agar klien AI jarak jauh atau cloud bisa terhubung dengan aman. Hanya port `:8767` yang diekspos; Dashboard Admin (`:8768`) tetap terkunci di `127.0.0.1`.

#### Opsi 1: Tailscale (Direkomendasikan, Default Funnel URL `https://*.ts.net`)

1. **Pasang dan login ke Tailscale:**
   - **Windows 10/11:** Pasang lewat `winget install -e --id Tailscale.Tailscale` (atau unduh installer `.exe`/`.msi` dari `tailscale.com/download`), lalu klik ikon Tailscale di tray dan pilih **Log in**. Gemini Omni mencari `tailscale.exe` di `PATH` atau `C:\Program Files\Tailscale\tailscale.exe`.
   - **macOS:** Pasang versi **Standalone** atau **App Store** lalu buat symlink CLI ke `PATH` (`sudo ln -s /Applications/Tailscale.app/Contents/MacOS/Tailscale /usr/local/bin/tailscale`), **atau** pasang versi open-source CLI lewat Homebrew (`brew install --formula tailscale && sudo brew services start tailscale && sudo tailscale up`). *(Port forwarding berjalan di ketiga varian; berbagi file/direktori lewat Funnel memerlukan varian open-source.)*
   - **Linux:**
     ```bash
     curl -fsSL https://tailscale.com/install.sh | sh
     sudo tailscale up
     # Opsional: izinkan user non-root mengelola Serve/Funnel
     sudo tailscale set --operator="$USER"
     ```
2. **Pastikan Tailscale aktif:**
   ```bash
   tailscale status --json
   ```
   Pastikan `"BackendState": "Running"` dan `"DNSName"` di dalam `"Self"` tidak kosong (contoh: `my-pc.tail1234.ts.net.`). Funnel memerlukan Tailscale **v1.38.3 atau lebih baru**.
   - **Cegah Tailscale mengganggu Wi-Fi / DNS lokal (disarankan):**
     ```bash
     # Semua OS: matikan override DNS Tailscale (Funnel & Serve tetap berjalan normal)
     tailscale set --accept-dns=false
     ```
     ```powershell
     # Windows (PowerShell Administrator): jaga prioritas Wi-Fi/Ethernet di atas adapter Tailscale
     Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4 -InterfaceMetric 100
     Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv6 -InterfaceMetric 100
     ipconfig /flushdns
     ```
3. **Aktifkan prasyarat tailnet** (di Tailscale Admin Console `https://login.tailscale.com/admin/`):
   - **DNS -> MagicDNS:** Aktifkan **MagicDNS** (wajib untuk `private` Serve maupun `public` Funnel).
   - **DNS -> HTTPS Certificates:** Klik **Enable HTTPS** dan setujui bahwa nama perangkat serta domain tailnet dicatat di log publik Certificate Transparency. Hindari menyalakan/mematikan berulang kali karena batas *rate limit* Let's Encrypt bisa menahan permintaan hingga sekitar 34 jam.
   - **Access controls -> Funnel** *(khusus mode `public`)*: Buka bagian **Funnel** lalu klik **Add Funnel to policy** (atau tambahkan blok `nodeAttrs` di bawah sebagai Owner/Admin/Network admin). Propagasi DNS publik domain `*.ts.net` baru bisa memakan waktu hingga ~10 menit.
     ```json
     "nodeAttrs": [
       {
         "target": ["autogroup:member"],
         "attr": ["funnel"]
       }
     ]
     ```
4. **Jalankan tunnel Tailscale (pilih salah satu cara):**
   - **Dashboard Admin (paling mudah):** Buka `http://127.0.0.1:8768/` -> kartu **Tunnel MCP** -> pilih **Mode Tunnel** `tailscale`, **Eksposur Tailscale** `private` (Serve, khusus tailnet) atau `public` (Funnel, internet publik), **Port HTTPS** (`443`, `8443`, atau `10000`), lalu klik **Buka Tunnel MCP**. Salin URL dari **URL Endpoint MCP Aktif**.
   - **CLI / `start.ps1`:**
     ```powershell
     # Windows: public (internet, Funnel - default di v0.6.3) atau private (khusus tailnet, Serve)
     .\scripts\start.ps1 -Tunnel tailscale -Expose public
     .\scripts\start.ps1 -Tunnel tailscale -Expose private -HttpsPort 8443
     ```
     ```bash
     # macOS / Linux
     ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
     ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
     ```
     *(Tambahkan `--tunnel-force-overwrite` hanya saat memanggil `gemini-omni serve` langsung jika memang sengaja ingin menimpa mapping asing di port tersebut.)*
   - **`config.json` & Admin API:**
     ```json
     "tunnel": {
       "mode": "tailscale",
       "target_port": 8767,
       "expose": "public",
       "https_port": 443,
       "force_overwrite": false,
       "tunnel_idle_timeout_minutes": 0
     }
     ```
     ```bash
     curl -X POST http://127.0.0.1:8768/api/tunnel/start \
       -H "x-admin-token: $(cat admin-token.txt)" \
       -H "Content-Type: application/json" \
       -d '{"mode":"tailscale","expose":"public","https_port":8443}'
     ```
5. **Cek status, perilaku keamanan, dan cara menghentikan:**
   - Di balik layar, Gemini Omni menjalankan `tailscale serve --bg --https=<port> 127.0.0.1:<mcp_port>` (`private`) atau `tailscale funnel --bg --https=<port> 127.0.0.1:<mcp_port>` (`public`).
   - URL aktif otomatis ditulis ke `public-url.txt`: `https://<dns>[:<port>]/{token}/mcp`, `/{token}/sse`, dan `/health`.
   - **Proteksi konflik:** Startup menolak port selain `443`, `8443`, atau `10000`, menolak menimpa mapping Serve/Funnel milik aplikasi lain kecuali `force_overwrite` bernilai `true`, dan **menolak menaikkan (eskalasi)** mapping privat `Serve` milik layanan lain menjadi `Funnel` publik. Perintah stop hanya menghapus mapping milik Gemini Omni:
     ```bash
     ./target/release/gemini-omni tunnel status --json
     ./target/release/gemini-omni tunnel stop
     ```
   - **Tips keamanan untuk `public` Funnel:** Pakai token TTL pendek `omni1.*` (`gemini-omni mcp-token --ttl 30m --scope readonly --json`) ketimbang membagikan URL token master permanen, dan pertimbangkan mengisi `tunnel.tunnel_idle_timeout_minutes` (mis. `15` atau `30`).

#### Opsi 2: Cloudflare Quick Tunnel (URL Sementara `*.trycloudflare.com`)

Butuh `cloudflared` di `PATH` (atau di `C:\Program Files (x86)\cloudflared\` / `C:\Program Files\cloudflared\` pada Windows). Tanpa akun; URL berubah tiap restart:

```powershell
# Windows
.\scripts\start.ps1 -Tunnel cloudflare
```
```bash
# macOS / Linux
./target/release/gemini-omni serve --tunnel cloudflare
```

---

### Pengaturan Tambahan (Opsional)

Kamu boleh melewati seluruh bagian ini jika pemasangan dasar di atas sudah cukup.

<details>
<summary><strong>Tambah Banyak Akun Google (Failover Otomatis)</strong></summary>

Tambahkan 2 akun Google atau lebih agar Gemini Omni otomatis pindah saat satu akun kena batas (`429`) atau sesi habis (`401`):
- **Ekstensi:** Login Gemini di beberapa profil/tab browser lalu klik **Sync to Gemini Omni** di masing-masing (atau **Sync All Tabs**).
- **CLI:** Jalankan `cdp-login` dengan nama `--account` berbeda:
  ```bash
  ./target/release/gemini-omni cdp-login --account backup1 --label "Cadangan Kerja"
  ./target/release/gemini-omni models sync
  ```
- Atur strategi di Dashboard Admin (`http://127.0.0.1:8768/`) atau `config.json` (`gateway.routing_strategy`): `priority_failover` (default), `round_robin`, atau `pinned`.

</details>

<details>
<summary><strong>Otomatis Jalan Saat Login OS (Autostart)</strong></summary>

**Windows (Default ON sejak `v0.6.3`, termasuk retry otomatis Tailscale Funnel saat boot):**
- Nyalakan/matikan kapan saja dari **Dashboard Admin -> Dasbor -> Auto-Startup Windows (+ Tailscale Funnel)**, atau lewat CLI / PowerShell:
```powershell
# Skrip PowerShell
.\scripts\install-autostart.ps1 -Status
.\scripts\install-autostart.ps1 -Enable
.\scripts\install-autostart.ps1 -Disable

# CLI native
.\gemini-omni.exe autostart status --json
.\gemini-omni.exe autostart enable
.\gemini-omni.exe autostart disable
```
*(Saat aktif di latar belakang Windows, **logo universal Gemini Omni** muncul di Windows System Tray / Hidden Icons. Klik kanan untuk membuka Dashboard, menyalin URL MCP aktif, atau **Exit / Hentikan Gemini Omni** secara bersih.)*

**macOS (`launchd`):** Simpan sebagai `~/Library/LaunchAgents/com.gemini-omni.plist` (ganti `/path/to/gemini-omni`):
```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.gemini-omni</string>
  <key>ProgramArguments</key>
  <array>
    <string>/path/to/gemini-omni/target/release/gemini-omni</string>
    <string>serve</string><string>--data-dir</string><string>/path/to/gemini-omni</string>
  </array>
  <key>WorkingDirectory</key><string>/path/to/gemini-omni</string>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardOutPath</key><string>/path/to/gemini-omni/logs/launchd.out.log</string>
  <key>StandardErrorPath</key><string>/path/to/gemini-omni/logs/launchd.err.log</string>
</dict>
</plist>
```
Jalankan `mkdir -p /path/to/gemini-omni/logs && launchctl load -w ~/Library/LaunchAgents/com.gemini-omni.plist`.

**Linux (`systemd --user`):** Simpan sebagai `~/.config/systemd/user/gemini-omni.service` (ganti `/path/to/gemini-omni`):
```ini
[Unit]
Description=Gemini Omni Daemon
After=network-online.target

[Service]
Type=simple
WorkingDirectory=/path/to/gemini-omni
ExecStart=/path/to/gemini-omni/target/release/gemini-omni serve --data-dir /path/to/gemini-omni
Restart=on-failure
RestartSec=3

[Install]
WantedBy=default.target
```
Jalankan `systemctl --user daemon-reload && systemctl --user enable --now gemini-omni` (untuk VPS headless, tambahkan `loginctl enable-linger "$USER"`).

</details>

<details>
<summary><strong>Opsi Lanjutan (Feature Flags, Token Zero-Trust, Env Vars, Upgrade)</strong></summary>

- **Cargo Feature Flags** (`default = ["cdp-browser", "tray", "telegram"]`):
  ```bash
  cargo build --release --no-default-features                        # Minimal headless
  cargo build --release --no-default-features --features telegram    # Headless + Telegram
  cargo build --release --no-default-features --features cdp-browser # Desktop tanpa tray
  ```
- **Peluncuran terisolasi & subagent relay:**
  ```bash
  ./target/release/gemini-omni launch claude --dry-run
  ./target/release/gemini-omni launch agy
  ./target/release/gemini-omni relay install --target antigravity
  ./target/release/gemini-omni relay install --target claude
  ```
- **Port & folder data kustom:**
  ```bash
  ./target/release/gemini-omni serve --data-dir /srv/gemini-omni --gateway-port 8081 --mcp-port 8767 --admin-port 8768
  ```
  `admin.host` terkunci ke `127.0.0.1` dan bentrok port langsung gagal saat startup.
- **Token HMAC berbatas waktu (`omni1.*`):**
  ```bash
  ./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json
  ./target/release/gemini-omni mcp-token --ttl 2h --scope full --ip 203.0.113.10 --json
  ```
- **Skills & plugin MCP:**
  ```bash
  ./target/release/gemini-omni skills sync --json
  ./target/release/gemini-omni skills search "readme audit" --limit 5
  ./target/release/gemini-omni plugins list --json
  ./target/release/gemini-omni plugins enable <plugin-id>
  ./target/release/gemini-omni plugins sync --json
  ```
- **Environment variables:**
  - `OMNI_CDP_BROWSER_BIN`: Lokasi kustom binary Chrome/Brave/Edge/Chromium.
  - `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS`: Atur ulang interval perawatan SQLite.
  - `GEMINI_OMNI_TELEGRAM_TOKEN` / `GEMINI_OMNI_TELEGRAM_CHATS`: Token bot & daftar chat ID Telegram.
  - `GEMINI_OMNI_LOOPBACK_UPSTREAM`: Override upstream lokal untuk pengujian.
- **Upgrade bertahap & kompresi SQLite:** Di Windows tersedia `scripts/swap-restart.ps1` dan `scripts/cutover-to-prod.ps1`. Kompresi `omni.db` bisa dipicu lewat `POST http://127.0.0.1:8768/api/control/maintenance?vacuum=1` dengan header `x-admin-token: <admin-token.txt>`.

</details>

### Troubleshooting

<details>
<summary><strong>Masalah Umum dan Cara Mengatasinya</strong></summary>

| Masalah | OS | Solusi |
| :--- | :--- | :--- |
| `error: feature edition2024 is required` | Semua | Versi Rust di bawah 1.85. Jalankan `rustup update stable` dan cek `rustc --version`. |
| `linker 'link.exe' not found` | Windows | Pasang Visual Studio Build Tools dengan centang **Desktop development with C++**, lalu buka ulang PowerShell. |
| `running scripts is disabled on this system` | Windows | Jalankan `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1` atau langsung `.\target\release\gemini-omni.exe serve`. |
| `HTTP 401 Unauthorized` di `:8081` | Semua | Kirim header `Authorization: Bearer <secret-token.txt>` atau aktifkan `"allow_unauthenticated_localhost": true` di bagian `"gateway"` pada `config.json`. |
| `No Chrome/Brave/Edge binary found` | Semua | Pasang browser berbasis Chromium atau atur `OMNI_CDP_BROWSER_BIN` ke lokasi lengkap file browser. |
| Alat screenshot / mouse / keyboard gagal | macOS | Beri izin **Screen Recording** dan **Accessibility** di **System Settings -> Privacy & Security**. |
| Gagal build di `gtk-sys` / `libappindicator` | Linux | Pasang `libgtk-3-dev libayatana-appindicator3-dev` atau build dengan `--no-default-features --features cdp-browser`. |
| Sinkron cookie di VPS Linux Headless | Linux | Lakukan port forwarding `ssh -L 8768:127.0.0.1:8768 user@vps`, lalu jalankan ekstensi di browser lokal memakai `admin-token.txt` dari VPS. |
| `PortCollision` / `address already in use` | Semua | Hentikan proses yang masih aktif (`.\scripts\start.ps1 -Stop`) atau ganti port lewat `--gateway-port`, `--mcp-port`, `--admin-port`. |
| `Tailscale binary not found` | Semua | Pasang Tailscale (`winget install -e --id Tailscale.Tailscale` di Windows, `curl -fsSL https://tailscale.com/install.sh \| sh` di Linux). Di macOS, symlink `/Applications/Tailscale.app/Contents/MacOS/Tailscale` ke `/usr/local/bin/tailscale` atau pakai `brew install --formula tailscale`. |
| `Tailscale BackendState is '...'` / `MagicDNS name is empty` | Semua | Jalankan `tailscale up` (atau login lewat ikon tray) lalu aktifkan **MagicDNS** dan **HTTPS Certificates** di menu **DNS** Tailscale Admin Console. |
| `Funnel not available` / *rate limit* sertifikat | Semua | Butuh Tailscale v1.38.3+. Tambahkan atribut node `funnel` di **Access controls**, gunakan port HTTPS `443`, `8443`, atau `10000`, tunggu hingga ~10 menit untuk propagasi DNS publik, dan hindari toggle HTTPS berulang (limit Let's Encrypt bisa menahan ~34 jam). |
| `ConflictRefused` / `refusing to escalate to public Funnel` | Semua | Port HTTPS Tailscale tersebut dipakai layanan lain. Pilih `8443` atau `10000`, cek `tailscale serve status`, atau pakai `--tunnel-force-overwrite` (mapping `Serve` privat asing tidak akan dinaikkan ke `Funnel` publik). |
| DNS lambat atau Wi-Fi lag saat Tailscale Funnel menyala | Windows / Semua | Jalankan `tailscale set --accept-dns=false` (tidak memengaruhi Funnel). Di Windows, jalankan juga `Set-NetIPInterface -InterfaceAlias "Tailscale" -AddressFamily IPv4 -InterfaceMetric 100`, ulangi untuk `IPv6`, lalu `ipconfig /flushdns` di PowerShell Administrator agar metric Tailscale (`5`) tidak mengambil alih DNS lokal. |
| `MCP server '...' initialize timed out` | Semua | Uji perintah `stdio` secara mandiri (batas timeout 20 detik). Di Windows, `npx`/`npm`/`uvx`/`bunx`/`.cmd`/`.bat` otomatis dibungkus lewat `cmd /c`. |
| `HTTP 401` pada `/{token}/mcp` atau `?token=` | Semua | Gunakan path token, `Authorization: Bearer <token>`, atau `X-Api-Key`. Query string (`?token=`) secara default hanya menerima token `omni1.*` (`server.mcp_allow_legacy_query_master_token: false`). |

</details>

---

## Layanan dan Port

| Simbol | Layanan | Alamat | Fungsi |
| :---: | :--- | :--- | :--- |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo umum Gemini Omni"> | **LLM Gateway** | `http://127.0.0.1:8081` | Endpoint OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`, `/v1/messages/count_tokens`), Google (`/v1beta/models`), dan `/v1/agent/run` dengan pool multi-akun, failover 429/401, dan hingga 6 lampiran gambar per permintaan. |
| <img src="assets/brand/mcp-logo.svg" width="28" height="28" alt="Logo server MCP Gemini Omni"> | **PC MCP Server** | `http://127.0.0.1:8767` | Streamable HTTP (`/mcp`, `/{token}/mcp`), SSE (`/sse`, `/{token}/sse`), metadata ikon (`/logo.png`), dan endpoint `/health` minimal tanpa autentikasi untuk tool PC lokal serta plugin MCP eksternal. |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo Admin SPA Gemini Omni"> | **Admin SPA & Agent** | `http://127.0.0.1:8768` | Dashboard khusus localhost (aset tertanam di binary lewat `rust-embed`) untuk routing, batas pemakaian, plugin, skills, access scope, approval, snapshot undo, dan chat agen lokal. |
| <img src="assets/brand/extension-logo.svg" width="28" height="28" alt="Logo ekstensi Cookie Sync Gemini Omni"> | **Ekstensi Cookie Sync** | `extension/` (MV3) | Ekstensi Chromium (`v3.0.0`) yang menyinkronkan cookie sesi Google multi-akun, token XSRF, dan tier model Gemini terdeteksi langsung ke `127.0.0.1:8768`. |

## Arsitektur

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/architecture-light.svg">
    <img src="assets/readme/architecture-light.svg" alt="Arsitektur Workspace 7-Crate Gemini Omni" width="100%">
  </picture>
</p>

Workspace ini terdiri dari 7 crate: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills`, dan `omni-tools`.

## Perintah CLI

| Perintah | Ringkasan |
| :--- | :--- |
| `serve` | Menjalankan Gateway (`:8081`), MCP (`:8767`), dan Admin (`:8768`) dalam satu daemon |
| `doctor` | Memeriksa kesiapan runtime, SQLite FTS5, dan root skill AGY lokal (`--json`, `--live-probe`) |
| `status` | Menampilkan kesiapan dan versi daemon (`--json`) |
| `skills` | Menyinkronkan dan mencari AGY / Open Agent Skills di indeks SQLite FTS5 (`sync`, `search`) |
| `plugins` | Mendeteksi, mengaktifkan, menonaktifkan, dan menyinkronkan plugin eksternal (REA, `rust-anything`, AGY, Claude) |
| `models` | Memeriksa atau menyinkronkan model Gemini Web per akun ke `omni.db` (`sync`, `list`) |
| `tunnel` | Memeriksa atau menghentikan tunnel MCP Tailscale atau Cloudflare (`status`, `stop`) |
| `autostart` | Mengatur auto-startup boot Windows termasuk Tailscale Funnel (`status`, `enable`, `disable`) |
| `mcp-token` | Membuat token HMAC TTL stateless (`omni1.*`, `full` atau `readonly`, opsional `--ip`) |
| `cdp-login` | Membuka jendela login Chromium terisolasi via CDP (`--account <id>`) |
| `connect` | Membuat, menulis, atau menghapus konfigurasi klien (`gemini`, `claude`, `opencode`, `codex`, `cursor`, atau `all`) |
| `launch` | Menjalankan `claude` atau `agy` di env Gemini Omni terisolasi tanpa mengubah pengaturan global (`--dry-run` tersedia) |
| `relay` | Memasang file relay subagent sadar-tier untuk `antigravity` atau `claude` |

## Penggunaan API Gateway

Mulai `v0.6.1`, `:8081` bersifat **fail-closed secara default**: saat `gateway.api_keys` kosong, `gateway.allow_unauthenticated_localhost` tetap `false`, sehingga klien wajib mengirim token dari `secret-token.txt` (atau mengubah `gateway.allow_unauthenticated_localhost = true` secara eksplisit di `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Halo"}]}'
```

<details>
<summary>Contoh OpenAI Python SDK &amp; Google Gemini API</summary>

```python
from pathlib import Path
from openai import OpenAI

api_key = Path("secret-token.txt").read_text().strip()
client = OpenAI(base_url="http://127.0.0.1:8081/v1", api_key=api_key)
resp = client.chat.completions.create(
    model="gemini-4-neon@think=medium",
    messages=[{"role": "user", "content": "Ringkas workspace saat ini."}],
)
print(resp.choices[0].message.content)
```

Untuk klien bergaya Gemini, arahkan base URL ke `http://127.0.0.1:8081` dan panggil `/v1beta/models/{model}:generateContent` dengan header `x-goog-api-key`.

</details>

## Keamanan dan Pemeliharaan

- **Kontrol akses MCP:** Token HMAC-SHA256 TTL berskop (`omni1.*`, `readonly` atau `full`, penguncian IP opsional), parsing `X-Forwarded-For` valid paling kanan hanya jika TCP peer langsung adalah loopback (`127.0.0.1` atau `::1`), CORS `Origin` ketat, dan `Fail2BanStore`.
- **Autentikasi fail-closed dan rotasi atomik:** TOTP Admin menolak login dengan HTTP `503` jika diaktifkan saat `admin-totp.txt` tidak ada atau kosong. Rotasi darurat menulis ulang token secara atomik dan menyegarkan `SecretScrubber`.
- **Kontrol path dan tool:** Direktori OS terproteksi (`C:\Windows`, `C:\Program Files`, `/etc`, `/usr`) dan file rahasia (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`, `config.json`, `omni.db`) diblokir. Tool destruktif memerlukan persetujuan serta merekam snapshot undo, sementara `SecretScrubber` menyamarkan token dari log dan output tool.

<details>
<summary>Aset Merek &amp; Identitas Visual (<code>assets/brand/</code>)</summary>

Semua ikon dan banner sosial mengikuti sistem desain repositori ([`design.md`](design.md) dan [`assets/brand/DESIGN_PHILOSOPHY.md`](assets/brand/DESIGN_PHILOSOPHY.md)): Obsidian (`#13161D`), Warm Paper (`#F4F5F7`), Terracotta (`#C2410C` / `#EA580C`), Teal (`#0F766E` / `#14B8A6`), dan Amber (`#B45309` / `#F59E0B`).

| Aset | Sumber & Ekspor | Target Tersinkronisasi |
| :--- | :--- | :--- |
| **Logo Umum** | [`assets/brand/logo.svg`](assets/brand/logo.svg), [`logo.png`](assets/brand/logo.png) | `web/logo.png` (128px), `web/favicon.png` (32px) |
| **Logo Server MCP** | [`assets/brand/mcp-logo.svg`](assets/brand/mcp-logo.svg), [`mcp-logo.png`](assets/brand/mcp-logo.png) | `web/mcp-logo.png` (disajikan `mcp.rs` di `/logo.png`) |
| **Logo Ekstensi** | [`assets/brand/extension-logo.svg`](assets/brand/extension-logo.svg), [`extension-logo.png`](assets/brand/extension-logo.png) | `extension/icons/icon{16,32,48,128}.png` |
| **Banner Repositori** | [`assets/brand/banner.png`](assets/brand/banner.png) (1600x480) | Pratinjau sosial GitHub dan catatan rilis |

<p align="center">
  <img src="assets/brand/banner.png" alt="Banner editorial repositori Gemini Omni" width="100%">
</p>

</details>

## Ucapan Terima Kasih

Gemini Omni terinspirasi dari dua proyek open-source berikut:

- [AmajinXLab/gemini-pc-agent](https://github.com/AmajinXLab/gemini-pc-agent)
- [Sophomoresty/gemini-web2api](https://github.com/Sophomoresty/gemini-web2api)

## Lisensi

Berlisensi di bawah [MIT License](LICENSE).
