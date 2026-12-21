# PRD & MVP Roadmap: Gemini Omni `v0.6.3` (Always-On Funnel, System Tray, Focused Control Plane & Extensibility Guide)

| Atribut | Detail |
| :--- | :--- |
| **Target Rilis** | `gemini-omni v0.6.3` (upgrade dari `v0.6.2`) |
| **Repositori** | `E:\Test\Gemini-Omni` (Rust Edition 2024, 7-crate workspace + Embedded Admin SPA + Scripts + Docs 5 bahasa) |
| **Tujuan Utama** | Menjadikan Gemini Omni selalu siap pakai sejak Windows boot dengan Tailscale Funnel aktif dan System Tray logo universal + opsi Exit, memangkas friksi setup (AI maupun manual), memfokuskan Dashboard sebagai Control Plane murni tanpa Chat Agen Lokal, serta melengkapi panduan setup Gemini MCP dan penambahan Skill/Plugin manual. |
| **Skill & Gate Aktif** | `antislop` (`during`), `antislop-ui`, `github-awesome-readme` |

---

## 1. Ringkasan Eksekutif & Masalah yang Diselesaikan

Pada `v0.6.2`, Gemini Omni sudah memiliki fondasi daemon Rust, gateway multi-akun, MCP server (`:8767`), dan installer prebuilt. Terdapat tujuh celah pengalaman pengguna yang dituntaskan pada `v0.6.3`:

1. **Daemon & Tunnel tidak otomatis aktif saat PC dinyalakan ulang:** Auto-startup Windows belum aktif secara default saat instalasi, default `TunnelConfig.expose` masih `"private"` (Serve) alih-alih `"public"` (Funnel), dan belum ada retry loop ketika service Tailscale baru bangun pasca-boot Windows.
2. **Alur setup masih terpecah dan rawan error:** Pengguna harus melompat dari bagian instalasi ke bagian Tailscale di bawah README, lalu menyalakan Funnel secara terpisah tanpa verifikasi otomatis di script installer.
3. **Dashboard masih memuat fitur Chat Agen Lokal:** Fitur chat lokal di Dashboard membuat navigasi lebih ramai dan mengaburkan fokus utama Gemini Omni sebagai pusat kontrol Skill, Plugin/MCP, dan AI Gateway untuk client eksternal (Codex, Claude Code, OpenCode, Cursor/Cline, Gemini).
4. **Belum ada panduan & preset siap salin untuk "Add MCP Server" di Gemini:** Tab Connect baru menyediakan Claude Code, OpenCode, Codex, dan Cursor/Cline, belum menyertakan alur khusus penambahan MCP server di Gemini.
5. **Belum ada panduan terstruktur untuk menambah Skill dan Plugin secara manual:** Pengguna yang ingin membuat `SKILL.md` sendiri atau mendaftarkan server MCP / plugin folder baru harus menebak direktori pemindaian dan format manifest.
6. **Navigasi README panjang kurang cepat dipindai:** Daftar isi masih berbentuk daftar bullet panjang, belum berbentuk tabel ringkas yang memetakan topik dan target pengguna.
7. **Tidak ada indikator System Tray aktif dan tombol keluar cepat:** Saat berjalan tersembunyi di background Windows, ikon tray belum aktif secara default dan belum memiliki Win32 message loop maupun menu klik kanan **Exit / Hentikan Gemini Omni**.

---

## 2. Spesifikasi Fungsional (Functional Requirements)

### FR-01: Auto-Startup Windows (Default ON, Bisa Di-OFF) + Tailscale Funnel Otomatis
- **Default Konfigurasi (`crates/omni-core/src/config.rs`):**
  - `TunnelConfig::default()`: `mode = "tailscale"`, `expose = "public"` (Tailscale Funnel), `https_port = 443`.
  - `FeaturesConfig`: tambah `autostart_enabled: bool` (default `true` pada Windows, `false` pada non-Windows).
- **Resiliensi Boot Tailscale (`crates/omni-server/src/tunnel.rs`):**
  - Retry loop bertahap saat startup daemon ketika `tailscale status --json` belum `Running` (menunggu service Tailscale dan jaringan siap setelah Windows boot).
  - Diagnosa error spesifik untuk kondisi belum login (`NeedsLogin`) dan Funnel belum diaktifkan di Tailscale Admin Console (termasuk mengekstrak URL aktivasi jika tersedia).
- **Kontrol Native Windows Auto-Startup (`crates/omni-server/src/autostart.rs` + `scripts/install-autostart.ps1`):**
  - Mengelola shortcut `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\GeminiOmni.lnk` (target `scripts\start.ps1` tersembunyi).
  - CLI subcommand: `gemini-omni autostart status [--json]`, `gemini-omni autostart enable`, `gemini-omni autostart disable`.
  - Admin API: `GET /api/system/autostart`, `PUT /api/system/autostart`.
  - Dashboard UI: toggle switch **Auto-Startup Windows (+ Tailscale Funnel)** di Dasbor dan Pengaturan.

### FR-02: Setup Terpadu & Anti-Error (Non-Prompt AI, AI Prompt, & Manual)
- **Upgrade `scripts/install.ps1`:**
  - Parameter: `-InstallDir`, `-Version`, `-NoStart`, `-NoAutostart`, `-SkipTailscale`.
  - Otomatis menghentikan instance lama sebelum menimpa binary agar tidak gagal karena file lock.
  - Deteksi & bantu instal Tailscale via `winget` (dengan fallback tautan unduh bila `winget` tidak ada).
  - Cek status login Tailscale dan beri instruksi langsung untuk login + aktivasi Funnel.
  - Pasang Windows Auto-Startup secara default (kecuali `-NoAutostart`).
  - Jalankan daemon dengan Tailscale Funnel (`-Tunnel tailscale -Expose public`) dan cetak ringkasan URL Dashboard, Gateway, MCP Lokal, dan MCP Publik Funnel.
- **Upgrade `scripts/start.ps1` & `scripts/install.sh`:**
  - Cegah duplicate process / port collision, laporkan status tunnel & error diagnosa dengan jelas.
  - `scripts/install.sh` ikut mendeteksi Tailscale dan menampilkan petunjuk aktivasi Funnel yang rapi.

### FR-03: Hapus Chat Agen Lokal & Fokuskan Dashboard sebagai Control Plane
- Hapus tombol top-bar `Chat`, item sidebar `Chat Agen Lokal`, `<section id="tab-chat">`, seluruh handler/i18n/state chat lokal di `web/app.js`, dan aturan CSS chat di `web/style.css`.
- Fokuskan top-bar cepat ke: `Dasbor`, `Akun`, `Usage`, `Skill`, `Plugin & MCP`, `Gateway & Connect`.
- Terapkan filter `antislop` (`during`) + `antislop-ui`: nol em dash, nol kontrol mati, tetap responsif mobile & WCAG AA.

### FR-04: Setup & Panduan "Add MCP Server" di Gemini
- Tambah `ConnectTarget::Gemini` di `crates/omni-server/src/connect.rs` yang otomatis memakai URL Tailscale Funnel HTTPS aktif (`https://<node>.ts.net/<token>/mcp`), plus opsi Header Auth (`Authorization: Bearer <token>`), dan peringatan jelas jika Funnel belum aktif.
- Tambah tab **Gemini (Add MCP)** di `#tab-gateway` Dashboard dengan tombol salin URL sekali klik dan langkah klik di UI Gemini.
- Tambah bagian panduan **"Connect to Gemini (Add MCP Server)"** di README.

### FR-05: Panduan & Kontrol Menambah Skill dan Plugin Manual
- Expose daftar skill root yang dipindai melalui endpoint `/api/skills/roots` atau payload `/api/status`.
- Tambah panel collapsible **Cara Tambah Skill Manual (`SKILL.md`)** di tab `#tab-skills` (lokasi folder, template frontmatter YAML, tombol sinkron).
- Tambah panel collapsible **Cara Tambah Plugin / Server MCP Manual** di tab `#tab-tools` (`mcp_servers.json` untuk `stdio`/`http`, serta bundle `~/.gemini/config/plugins/<id>/plugin.json`).
- Dokumentasikan langkah lengkap di README untuk menambah Skill dan Plugin manual.

### FR-06: Table List Content di README & Sinkronisasi Dokumentasi
- Ganti `## Contents` / `## Daftar Isi` menjadi tabel Markdown 3 kolom (`Section`, `Focus`, `For`) di `README.md`, `README.id.md`, `README.de.md`, `README.fr.md`, dan `README.es.md`.
- Audit anti-slop README (nol em dash, semua `#anchor` valid, ground-truth 100% sesuai kode `v0.6.3`).

### FR-07: System Tray Icon (Logo Universal) & Menu Klik Kanan (Exit / Kill Process)
- Aktif secara default di Windows (`features.tray_enabled: cfg!(windows)`).
- Menggunakan logo universal Gemini Omni (`web/logo.png` / `assets/brand/logo.png`, di-resize tajam ke `32x32` RGBA).
- Menjalankan native Win32 message loop pada thread `omni-tray` sehingga ikon muncul di Windows System Tray / Hidden Icons dan merespons klik kanan.
- Menu klik kanan:
  1. `Gemini Omni v0.6.3 (Aktif)` (label status non-interaktif)
  2. `Buka Dashboard (http://127.0.0.1:8768/)`
  3. `Salin URL MCP Aktif`
  4. Separator
  5. `Exit / Hentikan Gemini Omni` (kirim sinyal `shutdown_tx`, hentikan tunnel & flush SQLite WAL, hapus `omni.pid`, dan paksa exit bersih setelah timeout pengaman 5 detik).

---

## 3. MVP Delivery Plan (Wave 1 - Wave 4)

1. **Wave 1 (Backend Core):** `config.rs`, `autostart.rs`, `tunnel.rs`, `tray.rs`, `connect.rs`, `lib.rs`, `admin/*` + unit tests.
2. **Wave 2 (Dashboard Control Plane):** `web/index.html`, `web/app.js`, `web/style.css`, `design.md`.
3. **Wave 3 (Scripts & Installers):** `scripts/install-autostart.ps1`, `scripts/start.ps1`, `scripts/install.ps1`, `scripts/install.sh`.
4. **Wave 4 (Docs, Version Bump `0.6.3` & QA):** `README.md`, `README.id.md`, `README.de.md`, `README.fr.md`, `README.es.md`, `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `cargo test --workspace`, dan lint README.
