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
  <img src="https://img.shields.io/badge/version-0.6.1-0F766E?style=flat-square" alt="Version 0.6.1">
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

- [Pratinjau Dashboard](#pratinjau-dashboard)
- [Kemampuan Utama](#kemampuan-utama)
- [Matriks Kompatibilitas OS](#matriks-kompatibilitas-os)
- [Panduan Pemasangan (Dari 0 hingga Advanced)](#panduan-pemasangan-dari-0-hingga-advanced)
  - [Level 1: Pemula (Dari 0 Banget)](#level-1-pemula-dari-0-banget)
  - [Level 2: Intermediate (Klien AI, Multi-Akun, Tunnel, Autostart)](#level-2-intermediate-klien-ai-multi-akun-tunnel-autostart)
  - [Level 3: Advanced (Feature Flags, Zero-Trust MCP, Env Vars, Operasional)](#level-3-advanced-feature-flags-zero-trust-mcp-env-vars-operasional)
  - [Troubleshooting Pemasangan](#troubleshooting-pemasangan)
- [Layanan dan Port](#layanan-dan-port)
- [Arsitektur](#arsitektur)
- [Perintah CLI](#perintah-cli)
- [Penggunaan API Gateway](#penggunaan-api-gateway)
- [Keamanan dan Pemeliharaan](#keamanan-dan-pemeliharaan)
- [Lisensi](#lisensi)

## Pratinjau Dashboard

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Dashboard lokal Admin SPA Gemini Omni (data demo tersanitasi)" width="100%">
</p>

<sub>Tangkapan layar statis dengan data telemetri demo tersanitasi dalam mode gelap: kartu pool multi-akun, grafik trafik 24 jam, KPI RAM/CPU/skills, dan status tunnel.</sub>

## Kemampuan Utama

- **68 tool PC lokal bawaan** dalam 14 kategori (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context`, dan `Skills`).
- **Pool multi-akun dan failover** lengkap dengan label tier, routing prioritas, pemulihan cooldown 429/401, soft limit per jam/hari, dan sinkronisasi cookie lewat ekstensi browser.
- **Hub plugin MCP eksternal** dengan penemuan `SKILL.md` progresif yang diindeks oleh SQLite FTS5 (`porter unicode61` dan `trigram`).
- **Default fail-closed sejak `v0.6.1`:** token HMAC TTL berskop (`omni1.*`), parsing `X-Forwarded-For` paling kanan khusus proxy loopback, pemblokiran direktori OS/file rahasia, antrean approval, snapshot undo, dan redaksi token `SecretScrubber`.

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

## Panduan Pemasangan (Dari 0 hingga Advanced)

Pilih jalur yang paling sesuai dengan kondisimu saat ini:

| Jalur | Untuk Siapa | Hasil Akhir |
| :--- | :--- | :--- |
| **[Level 1: Pemula](#level-1-pemula-dari-0-banget)** | Baru pertama kali compile Rust atau menjalankan server lokal | Toolchain terpasang, binary berhasil di-build, daemon aktif, 1 akun Google Gemini terhubung, Dashboard Admin bisa dibuka |
| **[Level 2: Intermediate](#level-2-intermediate-klien-ai-multi-akun-tunnel-autostart)** | Pengguna harian Claude Code, Cursor, OpenCode, Codex, atau akses jarak jauh | Klien AI otomatis terkonfigurasi, pool multi-akun failover, tunnel Tailscale/Cloudflare, autostart saat login OS |
| **[Level 3: Advanced](#level-3-advanced-feature-flags-zero-trust-mcp-env-vars-operasional)** | Power user, admin server/VPS, setup keamanan ketat | Custom build feature flags, token Zero-Trust HMAC TTL + kunci IP (`omni1.*`), env vars, upgrade bertahap, vacuum SQLite |

### Level 1: Pemula (Dari 0 Banget)

Semua langkah di bawah mengasumsikan komputer masih benar-benar kosong tanpa Git maupun Rust.

#### Langkah 0: Pasang Prasyarat (Pilih OS Kamu)

Gemini Omni memakai **Rust Edition 2024**, jadi dibutuhkan **Rust versi 1.85 atau lebih baru** (`rustc --version`).

<details open>
<summary><strong>Windows 10 / 11 (Disarankan)</strong></summary>

1. Buka **PowerShell** (tekan tombol `Win`, ketik `PowerShell`, klik **Windows PowerShell** atau **Terminal**).
2. Pasang **Git** dan **Rustup**:
   ```powershell
   winget install --id Git.Git -e --source winget
   winget install --id Rustlang.Rustup -e --source winget
   ```
3. Pasang **Microsoft C++ Build Tools** (wajib untuk linker Rust di Windows agar bisa membuat file `.exe`):
   - Unduh [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), jalankan installer, centang workload **Desktop development with C++**, lalu selesaikan instalasi.
   - Atau pasang lewat `winget`:
     ```powershell
     winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```
4. **Tutup lalu buka ulang PowerShell**, kemudian pastikan semua sudah terdeteksi:
   ```powershell
   git --version
   rustc --version
   cargo --version
   ```
   Pastikan `rustc --version` menunjukkan `1.85.0` ke atas. Jika sudah punya Rust lama, perbarui dengan `rustup update stable`.

</details>

<details>
<summary><strong>macOS (Apple Silicon &amp; Intel)</strong></summary>

1. Buka **Terminal** (`Cmd + Space`, ketik `Terminal`, tekan Enter).
2. Pasang **Xcode Command Line Tools** (sudah mencakup `git` dan C linker):
   ```bash
   xcode-select --install
   ```
3. Pasang **Rust** lewat `rustup`:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
4. Verifikasi instalasi (`rustc` wajib `1.85.0` atau lebih baru):
   ```bash
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>Linux Desktop (Ubuntu/Debian, Fedora, Arch)</strong></summary>

1. Pasang Git, compiler C, `pkg-config`, dan header GTK/X11 untuk fitur default `tray` serta tool GUI:
   ```bash
   # Ubuntu / Debian
   sudo apt update
   sudo apt install -y git build-essential pkg-config libgtk-3-dev libayatana-appindicator3-dev libxdo-dev

   # Fedora
   sudo dnf install -y git gcc pkgconf-pkg-config gtk3-devel libappindicator-gtk3-devel libxdo-devel

   # Arch Linux
   sudo pacman -S --needed git base-devel pkgconf gtk3 libayatana-appindicator xdotool
   ```
2. Pasang **Rust** lewat `rustup`:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
3. Verifikasi instalasi (`rustc` wajib `1.85.0` atau lebih baru):
   ```bash
   git --version
   rustc --version
   cargo --version
   ```

</details>

<details>
<summary><strong>Linux Headless / VPS (Tanpa Desktop GUI)</strong></summary>

1. Cukup pasang Git dan compiler C (SQLite sudah dibundel di dalam `rusqlite`, tidak perlu install paket SQLite terpisah):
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
   Pastikan kamu memakai flag `--no-default-features` pada Langkah 1 agar dependensi tray desktop tidak ikut dikompilasi.

</details>

#### Langkah 1: Clone dan Kompilasi Gemini Omni

Unduh kode sumber lalu kompilasi binary release. Kompilasi pertama membangun 7 crate Rust sekaligus menanamkan dashboard Admin ke dalam satu binary dan biasanya memakan waktu 2 sampai 5 menit tergantung CPU.

**Windows (PowerShell):**

```powershell
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```

Lokasi binary hasil build: `.\target\release\gemini-omni.exe`

**macOS / Linux Desktop (Bash / Zsh):**

```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release
```

Lokasi binary hasil build: `./target/release/gemini-omni`

**Linux Headless / VPS (Build minimal tanpa tray/CDP/Telegram):**

```bash
git clone https://github.com/AdikaRafi/gemini-omni.git
cd gemini-omni
cargo build --release --no-default-features
```

Lokasi binary hasil build: `./target/release/gemini-omni`

#### Langkah 2: Jalankan Daemon Pertama Kali

**Windows (Disarankan berjalan di latar belakang lewat `start.ps1`):**

```powershell
# Jalankan di background (mode lokal saja)
.\scripts\start.ps1

# Cek status hidup/mati, PID, dan pemakaian RAM
.\scripts\start.ps1 -Status

# Hentikan daemon kapan saja
.\scripts\start.ps1 -Stop
```

> Jika PowerShell memblokir eksekusi skrip `.ps1`, jalankan: `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`

**macOS / Linux (atau uji coba foreground di Windows):**

```bash
# Jalankan langsung di terminal (tekan Ctrl+C untuk berhenti)
./target/release/gemini-omni serve
```

Saat pertama kali dijalankan, Gemini Omni otomatis membuat file-file berikut di direktori data (secara default adalah folder repositori):

| File yang Dibuat | Fungsi | Rahasia? |
| :--- | :--- | :--- |
| `config.json` | Pengaturan port, strategi routing, allowlist/denylist keamanan, konfigurasi tunnel | Konfigurasi lokal |
| `omni.db` | Database SQLite lokal (mode WAL): daftar akun, katalog model, indeks skill FTS5, telemetri | Ya |
| `admin-token.txt` | Token login untuk Dashboard Admin (`http://127.0.0.1:8768/`) dan ekstensi Cookie Sync | **Ya (Rahasia)** |
| `secret-token.txt` | Token Bearer utama untuk LLM Gateway (`:8081`) dan MCP Server (`:8767`) | **Ya (Rahasia)** |

#### Langkah 3: Hubungkan Akun Google Gemini Pertama

Gemini Omni meneruskan permintaan API melalui sesi Google Gemini Web kamu. Pilih **Opsi A** (paling mudah untuk pengguna desktop) atau **Opsi B** (login browser otomatis lewat CLI).

**Opsi A: Ekstensi Browser (`extension/`)**

1. Buka browser berbasis Chromium lalu ketik `chrome://extensions` (Chrome), `brave://extensions` (Brave), atau `edge://extensions` (Edge).
2. Aktifkan **Developer mode** (tombol geser di kanan atas).
3. Klik **Load unpacked** lalu pilih folder `extension` di dalam direktori `gemini-omni`.
4. Buka [https://gemini.google.com/app](https://gemini.google.com/app) di tab baru dan pastikan kamu sudah login ke akun Google.
5. Klik ikon ekstensi **Gemini Omni Cookie Sync** di toolbar browser.
6. Buka file `admin-token.txt` dari folder `gemini-omni`, salin seluruh isinya, lalu tempel ke kolom **Admin Token** di popup ekstensi.
7. Opsional: isi **Account Label** (misalnya `Utama`), lalu klik **Sync to Gemini Omni**. Tunggu sampai kotak status menampilkan konfirmasi sukses.

**Opsi B: Login CDP Bawaan CLI (Tanpa Ekstensi)**

Jalankan dari folder `gemini-omni` (membutuhkan Chrome, Brave, Edge, atau Chromium terpasang):

```powershell
# Windows
.\target\release\gemini-omni.exe cdp-login --account main --label "Utama"
```

```bash
# macOS / Linux
./target/release/gemini-omni cdp-login --account main --label "Utama"
```

Sebuah jendela browser terisolasi akan terbuka ke `https://gemini.google.com/app`. Login seperti biasa; begitu cookie sesi terdeteksi, Gemini Omni menyimpannya ke `omni.db` secara otomatis.

#### Langkah 4: Buka Dashboard Admin dan Verifikasi

1. Buka `http://127.0.0.1:8768/` di browser.
2. Tempel isi `admin-token.txt` untuk masuk. Kamu akan melihat akun yang baru disinkronkan serta metrik sistem langsung.
3. Jalankan pemeriksaan kesiapan dan sinkronisasi daftar model Gemini akunmu:

```powershell
# Windows
.\target\release\gemini-omni.exe status --json
.\target\release\gemini-omni.exe doctor --json
.\target\release\gemini-omni.exe models sync
```

```bash
# macOS / Linux
./target/release/gemini-omni status --json
./target/release/gemini-omni doctor --json
./target/release/gemini-omni models sync
```

Untuk tes chat end-to-end langsung terhadap akun yang sudah terhubung, tambahkan `--live-probe`:

```bash
./target/release/gemini-omni doctor --live-probe
```

---

### Level 2: Intermediate (Klien AI, Multi-Akun, Tunnel, Autostart)

Setelah daemon aktif dan minimal satu akun Google terhubung, sambungkan alat coding harian dan otomasi berjalan di latar belakang.

#### 1. Hubungkan Claude Code, OpenCode, Codex, dan Cursor Otomatis (`connect`)

Perintah `connect` membuat atau menggabungkan konfigurasi LLM Gateway (`:8081`) dan MCP Server (`:8767`) secara otomatis. Token disamarkan di tampilan terminal kecuali kamu menambahkan `--show-secrets`.

```bash
# Pratinjau konfigurasi untuk semua klien (aman, tidak menulis file)
./target/release/gemini-omni connect all

# Tulis langsung ke klien pilihan (claude | opencode | codex | cursor | all)
./target/release/gemini-omni connect claude --write
./target/release/gemini-omni connect cursor --write
./target/release/gemini-omni connect opencode --write
./target/release/gemini-omni connect codex --write

# Hapus entri Gemini Omni dengan bersih jika ingin mengembalikan pengaturan
./target/release/gemini-omni connect claude --remove
```

*(Di Windows, ganti `./target/release/gemini-omni` dengan `.\target\release\gemini-omni.exe`.)*

#### 2. Peluncuran Terisolasi dan Subagent Relay (`launch` dan `relay`)

Jika tidak ingin menyentuh file konfigurasi global, jalankan `claude` atau `agy` dalam environment sementara yang langsung terarah ke Gemini Omni:

```bash
# Cek variabel environment terlebih dulu tanpa menjalankan klien
./target/release/gemini-omni launch claude --dry-run

# Jalankan Claude Code atau Antigravity terhubung ke Gemini Omni lokal
./target/release/gemini-omni launch claude
./target/release/gemini-omni launch agy
```

Pasang file relay subagent sadar-tier ke `~/.gemini/antigravity/skills` atau `~/.claude/agents`:

```bash
./target/release/gemini-omni relay install --target antigravity
./target/release/gemini-omni relay install --target claude
```

#### 3. Pool Multi-Akun dan Failover

Tambahkan 2 akun Google atau lebih agar Gemini Omni otomatis berpindah saat satu akun terkena batas laju (`429`) atau sesi kedaluwarsa (`401`):

- **Lewat Ekstensi:** Login ke Gemini di beberapa profil/tab browser lalu klik **Sync to Gemini Omni** di masing-masing akun (atau gunakan **Sync All Tabs**).
- **Lewat CLI:** Jalankan `cdp-login` dengan `--account` yang berbeda untuk tiap akun:
  ```bash
  ./target/release/gemini-omni cdp-login --account backup1 --label "Cadangan Kerja"
  ./target/release/gemini-omni models sync
  ```
- **Atur strategi routing** di Admin SPA (`http://127.0.0.1:8768/`) atau `config.json` pada `gateway.routing_strategy`:
  - `priority_failover` (default): Memakai akun sehat dengan prioritas tertinggi, lalu berpindah otomatis saat cooldown 429/401.
  - `round_robin`: Memutar permintaan secara bergantian ke akun-akun sehat.
  - `pinned`: Mengunci semua trafik ke `gateway.pinned_account_id`.

#### 4. Akses MCP Jarak Jauh lewat Tailscale atau Cloudflare Tunnel

Buka akses HTTPS aman ke server MCP lokal (`:8767`) agar klien AI cloud atau perangkat lain dapat memakai tool PC lokalmu.

- **Tailscale (Jaringan privat tailnet via Serve, atau HTTPS publik via Funnel pada port `443`, `8443`, atau `10000`):**
  Membutuhkan CLI `tailscale` yang sudah terpasang dan login.
  ```powershell
  # Windows: Privat (hanya perangkat dalam tailnet)
  .\scripts\start.ps1 -Tunnel tailscale -Expose private

  # Windows: HTTPS publik via Tailscale Funnel (:8443)
  .\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443
  ```
  ```bash
  # macOS / Linux
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
  ```
- **Cloudflare Quick Tunnel:**
  Membutuhkan `cloudflared` di `PATH`.
  ```bash
  ./target/release/gemini-omni serve --tunnel cloudflare
  ```
- **Cek atau hentikan tunnel aktif:**
  ```bash
  ./target/release/gemini-omni tunnel status --json
  ./target/release/gemini-omni tunnel stop
  ```
  Saat tunnel aktif, URL MCP lengkap ditulis ke file `public-url.txt`.

#### 5. Autostart Saat Login OS (Windows, macOS, Linux)

<details>
<summary><strong>Windows: Shortcut Folder Startup (Skrip Bawaan)</strong></summary>

```powershell
# Aktifkan shortcut autostart tersembunyi (%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\GeminiOmni.lnk)
.\scripts\install-autostart.ps1 -Enable

# Hapus shortcut autostart
.\scripts\install-autostart.ps1 -Disable
```

</details>

<details>
<summary><strong>macOS: launchd User Agent</strong></summary>

Simpan konfigurasi berikut ke `~/Library/LaunchAgents/com.gemini-omni.plist` (ganti `/path/to/gemini-omni` dengan lokasi absolut folder kamu):

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>com.gemini-omni</string>
  <key>ProgramArguments</key>
  <array>
    <string>/path/to/gemini-omni/target/release/gemini-omni</string>
    <string>serve</string>
    <string>--data-dir</string>
    <string>/path/to/gemini-omni</string>
  </array>
  <key>WorkingDirectory</key>
  <string>/path/to/gemini-omni</string>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <true/>
  <key>StandardOutPath</key>
  <string>/path/to/gemini-omni/logs/launchd.out.log</string>
  <key>StandardErrorPath</key>
  <string>/path/to/gemini-omni/logs/launchd.err.log</string>
</dict>
</plist>
```

Aktifkan atau matikan layanan:

```bash
mkdir -p /path/to/gemini-omni/logs
launchctl load -w ~/Library/LaunchAgents/com.gemini-omni.plist
# Untuk menghentikan dan menonaktifkan:
launchctl unload -w ~/Library/LaunchAgents/com.gemini-omni.plist
```

</details>

<details>
<summary><strong>Linux: systemd User Service</strong></summary>

Buat file `~/.config/systemd/user/gemini-omni.service` (ganti `/path/to/gemini-omni` dengan path absolut kamu):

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

Aktifkan dan pantau layanan:

```bash
systemctl --user daemon-reload
systemctl --user enable --now gemini-omni
systemctl --user status gemini-omni
journalctl --user -u gemini-omni -f
```

Di VPS headless agar service tetap hidup setelah sesi SSH ditutup, jalankan `loginctl enable-linger "$USER"`.

</details>

---

### Level 3: Advanced (Feature Flags, Zero-Trust MCP, Env Vars, Operasional)

#### 1. Cargo Feature Flags (Kompilasi Kustom)

`Cargo.toml` menyediakan tiga fitur opsional saat kompilasi (`default = ["cdp-browser", "tray", "telegram"]`):

| Fitur | Default | Fungsi |
| :--- | :--- | :--- |
| `cdp-browser` | Aktif | Tool otomasi browser via Chromium DevTools Protocol (`omni-tools/cdp-browser`) |
| `tray` | Aktif | Ikon system tray native (`tray-icon` + `image`) |
| `telegram` | Aktif | Bridge bot Telegram opsional (perlu `features.telegram_enabled = true` di `config.json`) |

Contoh kombinasi build:

```bash
# VPS headless / binary minimal (hanya Gateway + MCP + Admin + SQLite FTS5)
cargo build --release --no-default-features

# VPS headless + bridge Telegram
cargo build --release --no-default-features --features telegram

# Desktop tanpa ikon system tray (menghindari GTK3/AppIndicator di Linux)
cargo build --release --no-default-features --features cdp-browser
```

#### 2. Direktori Data Kustom, Port, dan Flag `serve`

Kamu bisa menjalankan beberapa instance terpisah (misalnya staging vs produksi) dengan mengarahkan `--data-dir` dan port ke lokasi berbeda:

```bash
./target/release/gemini-omni serve \
  --data-dir /srv/gemini-omni-prod \
  --gateway-port 8081 \
  --mcp-port 8767 \
  --admin-port 8768 \
  --tunnel tailscale \
  --tunnel-expose public \
  --tunnel-https-port 8443 \
  --tunnel-force-overwrite
```

Validasi konfigurasi yang ditegakkan otomatis:
- `admin.host` dikunci pada `127.0.0.1` (`ConfigError::InvalidAdminHost`) sehingga Admin SPA tidak pernah terekspos ke jaringan LAN/WAN.
- Bentrok port antar layanan aktif (`gateway`, `server`, `admin`) langsung ditolak saat startup (`ConfigError::PortCollision`).
- Port HTTPS Tailscale hanya menerima `443`, `8443`, atau `10000`.

#### 3. Token HMAC TTL Zero-Trust (`mcp-token`)

Daripada membagikan `secret-token.txt` utama ke klien pihak ketiga, terbitkan token HMAC-SHA256 berjangka pendek (`omni1.*`) dengan batasan hak akses dan penguncian IP opsional:

```bash
# Token MCP read-only berlaku 30 menit
./target/release/gemini-omni mcp-token --ttl 30m --scope readonly --json

# Token MCP akses penuh berlaku 2 jam, terkunci pada satu alamat IPv4/IPv6
./target/release/gemini-omni mcp-token --ttl 2h --scope full --ip 203.0.113.10 --json
```

Satuan TTL yang didukung: detik (`90s`), menit (`30m`), jam (`2h`), hari (`1d`).

#### 4. Pengindeksan Skills dan Hub Plugin MCP Eksternal

Sinkronkan direktori `SKILL.md` lokal ke indeks SQLite FTS5 (`porter unicode61` + `trigram` RRF) dan kelola plugin MCP eksternal (REA, `rust-anything`, AGY, Claude):

```bash
# Sinkronisasi dan cari skills lokal
./target/release/gemini-omni skills sync --json
./target/release/gemini-omni skills search "readme audit" --limit 5

# Lihat, aktifkan, nonaktifkan, dan sinkronkan plugin MCP eksternal
./target/release/gemini-omni plugins list --json
./target/release/gemini-omni plugins enable <plugin-id>
./target/release/gemini-omni plugins sync --json
```

#### 5. Referensi Environment Variables

Seluruh variabel environment yang dibaca langsung oleh daemon:

| Variabel | Komponen | Fungsi |
| :--- | :--- | :--- |
| `OMNI_CDP_BROWSER_BIN` | `omni-gemini` | Path eksplisit ke executable Chrome, Brave, Edge, atau Chromium untuk `cdp-login` dan pembaruan cookie headless |
| `GEMINI_OMNI_MAINTENANCE_INTERVAL_SECS` | `omni-server` | Mengubah interval pemeliharaan SQLite latar belakang (dalam detik) |
| `GEMINI_OMNI_TELEGRAM_TOKEN` | `omni-server` (`telegram`) | Token Bot API Telegram saat `features.telegram_enabled = true` |
| `GEMINI_OMNI_TELEGRAM_CHATS` | `omni-server` (`telegram`) | Daftar ID chat Telegram yang diizinkan (dipisahkan koma) |
| `GEMINI_OMNI_LOOPBACK_UPSTREAM` | `omni-gemini` | Override upstream loopback untuk pengujian dan mocking gateway lokal |

#### 6. Upgrade Binary Bertahap dan Pemeliharaan SQLite

- **Swap binary bertahap di Windows (`scripts/swap-restart.ps1`):** Menyalin binary baru dari `target-staging\release\gemini-omni.exe` ke `target\release\gemini-omni.exe` (membuat cadangan `gemini-omni.exe.bak`), menyalakan ulang daemon dengan Tailscale Funnel `:8443`, lalu menjalankan `models sync`.
- **Cutover produksi Windows (`scripts/cutover-to-prod.ps1`):** Menyalin artefak release dari `-SourceDir` ke `-ProdDir` dengan opsi dry-run (`-WhatIf`) dan `-SkipRestart`.
- **Kompaksi SQLite WAL:** `omni.db` berjalan dalam mode WAL dengan `PRAGMA auto_vacuum = INCREMENTAL`. Jalankan kompaksi dan klaim ulang ruang bebas kapan saja:

```powershell
# Windows (PowerShell)
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

```bash
# macOS / Linux (curl)
curl -X POST "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" \
  -H "x-admin-token: $(cat admin-token.txt)"
```

---

### Troubleshooting Pemasangan

<details>
<summary><strong>Kendala Umum Pemasangan per OS (Klik untuk Membuka)</strong></summary>

| Masalah | OS | Solusi |
| :--- | :--- | :--- |
| `error: feature edition2024 is required` | Semua | Toolchain Rust kamu lebih lama dari 1.85. Jalankan `rustup update stable` lalu cek `rustc --version`. |
| `linker 'link.exe' not found` | Windows | Pasang Visual Studio Build Tools dengan workload **Desktop development with C++**, lalu buka ulang PowerShell. |
| `running scripts is disabled on this system` | Windows | Jalankan `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1` atau langsung `.\target\release\gemini-omni.exe serve`. |
| `HTTP 401 Unauthorized` di `:8081` | Semua | Mulai `v0.6.1`, `:8081` fail-closed secara default. Kirim `Authorization: Bearer <secret-token.txt>` atau ubah `"allow_unauthenticated_localhost": true` di bawah `"gateway"` pada `config.json`. |
| `No Chrome/Brave/Edge binary found` | Semua | Pasang browser berbasis Chromium atau atur `OMNI_CDP_BROWSER_BIN` ke path lengkap binary browser kamu. |
| Tool screenshot atau mouse/keyboard gagal | macOS | Buka **System Settings -> Privacy & Security** lalu berikan izin **Screen Recording** dan **Accessibility** untuk terminal atau binary. |
| Build gagal pada `gtk-sys` / `libappindicator` | Linux | Pasang `libgtk-3-dev libayatana-appindicator3-dev` (Ubuntu/Debian) atau kompilasi tanpa tray: `cargo build --release --no-default-features --features cdp-browser`. |
| Sinkronisasi cookie di VPS Linux headless | Linux | Lakukan port forwarding dari desktop lokal (`ssh -L 8768:127.0.0.1:8768 user@vps`), lalu jalankan ekstensi Cookie Sync di browser lokal menuju `127.0.0.1:8768` menggunakan `admin-token.txt` dari VPS. |
| `PortCollision` atau `address already in use` | Semua | Port `:8081`, `:8767`, atau `:8768` sedang dipakai proses lain. Hentikan instance lama (`.\scripts\start.ps1 -Stop`) atau ganti lewat `--gateway-port`, `--mcp-port`, `--admin-port`. |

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
| `mcp-token` | Membuat token HMAC TTL stateless (`omni1.*`, `full` atau `readonly`, opsional `--ip`) |
| `cdp-login` | Membuka jendela login Chromium terisolasi via CDP (`--account <id>`) |
| `connect` | Membuat, menulis, atau menghapus konfigurasi klien (`claude`, `opencode`, `codex`, `cursor`, atau `all`) |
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

| Aset | Sumber &amp; Ekspor | Target Tersinkronisasi |
| :--- | :--- | :--- |
| **Logo Umum** | [`assets/brand/logo.svg`](assets/brand/logo.svg), [`logo.png`](assets/brand/logo.png) | `web/logo.png` (128px), `web/favicon.png` (32px) |
| **Logo Server MCP** | [`assets/brand/mcp-logo.svg`](assets/brand/mcp-logo.svg), [`mcp-logo.png`](assets/brand/mcp-logo.png) | `web/mcp-logo.png` (disajikan `mcp.rs` di `/logo.png`) |
| **Logo Ekstensi** | [`assets/brand/extension-logo.svg`](assets/brand/extension-logo.svg), [`extension-logo.png`](assets/brand/extension-logo.png) | `extension/icons/icon{16,32,48,128}.png` |
| **Banner Repositori** | [`assets/brand/banner.png`](assets/brand/banner.png) (1600x480) | Pratinjau sosial GitHub dan catatan rilis |

<p align="center">
  <img src="assets/brand/banner.png" alt="Banner editorial repositori Gemini Omni" width="100%">
</p>

</details>

## Lisensi

Berlisensi di bawah [MIT License](LICENSE).
