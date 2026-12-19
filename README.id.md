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
- [Panduan Pemasangan (Dari 0)](#panduan-pemasangan-dari-0)
  - [Cara Tercepat: Minta AI Agent Memasangkan](#cara-tercepat-minta-ai-agent-memasangkan)
  - [Pemasangan Manual Langkah demi Langkah](#pemasangan-manual-langkah-demi-langkah)
  - [Pengaturan Tambahan (Opsional)](#pengaturan-tambahan-opsional)
  - [Troubleshooting](#troubleshooting)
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

## Panduan Pemasangan (Dari 0)

Kamu **tidak perlu** pengalaman Rust atau server untuk memasang Gemini Omni. Ikuti saja langkahnya urut dari atas ke bawah. Di komputer yang benar-benar baru, prosesnya sekitar **10 sampai 15 menit** (sebagian besar hanya menunggu unduhan dan kompilasi pertama).

### Cara Tercepat: Minta AI Agent Memasangkan

Kalau kamu sudah memakai AI coding agent (seperti **Claude Code**, **Cursor**, **Antigravity**, **OpenCode**, atau **Codex**), cukup salin dan tempel prompt di bawah ini ke chat agent kamu. Agent akan mengecek OS, memasang alat yang kurang, membangun Gemini Omni, lalu berhenti saat waktunya kamu login ke Google.

```text
Tolong pasangkan dan siapkan Gemini Omni (https://github.com/AdikaRafi/gemini-omni.git) di komputer saya dari nol.

Ikuti langkah berikut dan jelaskan dengan bahasa yang mudah dimengerti:
1. Deteksi sistem operasi saya (Windows, macOS, Linux Desktop, atau VPS Linux tanpa GUI) dan arsitektur CPU.
2. Cek apakah Git, Rust/Cargo (versi 1.85.0 atau lebih baru), dan compiler C/C++ sudah terpasang:
   - Windows: Microsoft Visual Studio C++ Build Tools (workload "Desktop development with C++").
   - macOS: Xcode Command Line Tools (`xcode-select --install`).
   - Linux Desktop: git, build-essential/gcc, pkg-config, GTK3, libayatana-appindicator3, libxdo-dev.
   - Linux Headless/VPS: git dan build-essential/gcc (lewati library GUI desktop).
   Pasang atau perbarui yang belum ada. Minta izin saya dulu sebelum menjalankan perintah yang butuh akses admin/sudo.
3. Clone https://github.com/AdikaRafi/gemini-omni.git ke folder workspace yang rapi (sebutkan lokasi foldernya), lalu build versi release:
   - OS Desktop: `cargo build --release`
   - VPS Linux Headless: `cargo build --release --no-default-features`
   Jika muncul error edition2024 atau linker, perbaiki prasyaratnya lalu coba ulang.
4. Jalankan daemon Gemini Omni pertama kali:
   - Windows: `.\scripts\start.ps1` (gunakan `-ExecutionPolicy Bypass` jika skrip diblokir)
   - macOS / Linux: `./target/release/gemini-omni serve` di latar belakang (atau beri tahu perintah terminal yang harus tetap terbuka)
5. Tunggu hingga port 8081, 8767, dan 8768 aktif, lalu jalankan:
   - `status --json`
   - `doctor --json`
6. Berhenti sebentar dan pandu saya cara menghubungkan akun Google Gemini (lewat ekstensi di folder `extension/` atau perintah `cdp-login --account main --label "Primary"`). JANGAN membaca, mencetak, atau mengirim isi `admin-token.txt` atau `secret-token.txt` ke mana pun di luar komputer saya.
7. Setelah akun terhubung, jalankan `models sync` dan tanyakan klien AI mana (Claude Code, Cursor, OpenCode, atau Codex) yang ingin dihubungkan memakai `connect <client> --write`.
```

---

### Pemasangan Manual Langkah demi Langkah

Jika ingin memasang sendiri, ikuti Langkah 1 sampai 6 berikut ini.

**Apa itu terminal?**
- **Windows:** Tekan tombol `Win`, ketik `PowerShell`, lalu klik **Windows PowerShell** (atau **Terminal**).
- **macOS:** Tekan `Cmd + Space`, ketik `Terminal`, lalu tekan `Enter`.
- **Linux:** Buka **Terminal** dari menu aplikasi (atau tekan `Ctrl + Alt + T`).

#### Langkah 1: Pasang Alat Dasar (Pilih OS Kamu)

Gemini Omni memakai **Rust Edition 2024**, jadi dibutuhkan **Git**, **compiler C/C++**, dan **Rust 1.85 atau lebih baru**.

<details open>
<summary><strong>Windows 10 / 11 (Direkomendasikan)</strong></summary>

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
   sudo apt install -y git build-essential pkg-config libgtk-3-dev libayatana-appindicator3-dev libxdo-dev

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

#### Langkah 3: Jalankan Gemini Omni

**Windows (berjalan di latar belakang):**
```powershell
# Jalankan Gemini Omni
.\scripts\start.ps1

# Cek status jalan & pemakaian RAM
.\scripts\start.ps1 -Status

# Hentikan kapan saja
.\scripts\start.ps1 -Stop
```
> **Catatan:** Jika Windows memblokir eksekusi skrip `.ps1`, jalankan perintah ini:
> `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\start.ps1`

**macOS / Linux (atau uji langsung di terminal Windows):**
```bash
# Biarkan jendela terminal ini terbuka selama dipakai (Ctrl+C untuk berhenti)
./target/release/gemini-omni serve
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

#### Langkah 6 (Opsional): Hubungkan Aplikasi AI Kamu

Hubungkan **Claude Code**, **Cursor**, **OpenCode**, atau **Codex** secara otomatis ke Gemini Omni lokal:

```bash
# Lihat pratinjau konfigurasi tanpa mengubah file apa pun (aman)
./target/release/gemini-omni connect all

# Hubungkan satu klien (pilih: claude | cursor | opencode | codex | all)
./target/release/gemini-omni connect claude --write
./target/release/gemini-omni connect cursor --write
./target/release/gemini-omni connect opencode --write
./target/release/gemini-omni connect codex --write

# Hapus kembali konfigurasi Gemini Omni jika ingin batal
./target/release/gemini-omni connect claude --remove
```

*(Kalau tidak ingin mengubah config global, gunakan sesi terisolasi lewat `launch claude` atau `launch agy`.)*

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
<summary><strong>Akses MCP Jarak Jauh (Tailscale atau Cloudflare Tunnel)</strong></summary>

Buka akses server MCP lokal (`:8767`) lewat HTTPS agar bisa dijangkau klien AI jarak jauh/cloud.

- **Tailscale** (butuh CLI `tailscale` sudah login; port Funnel publik: `443`, `8443`, `10000`):
  ```powershell
  # Windows
  .\scripts\start.ps1 -Tunnel tailscale -Expose private
  .\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443
  ```
  ```bash
  # macOS / Linux
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose private
  ./target/release/gemini-omni serve --tunnel tailscale --tunnel-expose public --tunnel-https-port 8443
  ```
- **Cloudflare Quick Tunnel** (butuh `cloudflared` di `PATH`):
  ```bash
  ./target/release/gemini-omni serve --tunnel cloudflare
  ```
- Cek atau matikan tunnel:
  ```bash
  ./target/release/gemini-omni tunnel status --json
  ./target/release/gemini-omni tunnel stop
  ```
URL aktif otomatis ditulis ke `public-url.txt`.

</details>

<details>
<summary><strong>Otomatis Jalan Saat Login OS (Autostart)</strong></summary>

**Windows:**
```powershell
.\scripts\install-autostart.ps1 -Enable
# Untuk menonaktifkan:
.\scripts\install-autostart.ps1 -Disable
```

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

## Ucapan Terima Kasih

Gemini Omni terinspirasi dari dua proyek open-source berikut:

- [AmajinXLab/gemini-pc-agent](https://github.com/AmajinXLab/gemini-pc-agent)
- [Sophomoresty/gemini-web2api](https://github.com/Sophomoresty/gemini-web2api)

## Lisensi

Berlisensi di bawah [MIT License](LICENSE).
