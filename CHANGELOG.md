# Changelog

Semua perubahan penting pada **Gemini Omni** dicatat di sini.

## [0.6.4] - 2026-12-21

### Dioptimalkan (RAM < 50 MB & Disk All-Size < 25 MB)
- **Lazy On-Demand MCP Hub + Disk Schema Cache + Win32 Job Object Reaper (`crates/omni-tools/src/mcp_hub.rs`, `crates/omni-server/src/lib.rs`):**
  - Menyimpan skema `tools/list` server MCP eksternal ke `mcp_tool_cache.json` (dengan fingerprint SHA-256) sehingga startup daemon langsung mendaftarkan ratusan tool eksternal **tanpa men-spawn proses Node.js/Python saat idle**.
  - Sesi `stdio` eksternal hanya di-spawn saat tool-nya benar-benar dipanggil, dibungkus dalam **Win32 Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`)** agar seluruh pohon cucu proses (`cmd` -> `npx` -> `node`/`python` + `conhost`) mati bersih saat ditutup, serta dimatikan otomatis oleh background **MCP Idle Reaper** (default `server.mcp_stdio_idle_timeout_secs = 120`).
  - `GET /api/status` kini menyertakan `active_mcp_stdio_sessions`.
- **Pemangkasan `omni.db`, `omni.db-wal`, `undo/`, `logs/`, & Working Set RAM (`crates/omni-core/src/db.rs`, `crates/omni-tools/src/undo.rs`, `crates/omni-server/src/state.rs`):**
  - Menetapkan `PRAGMA journal_size_limit = 2097152` (batas WAL `2 MB`), `PRAGMA cache_size = -1500` (`1,5 MB`), batas retensi `context_blobs` maksimal 64 entri (TTL 2 jam), optimasi segmen FTS5 (`INSERT INTO context_fts/skills_fts/skills_trigram VALUES('optimize')`), `PRAGMA incremental_vacuum` penuh, dan `VACUUM` otomatis saat `freelist_count > 256`.
  - Menurunkan batas undo dari `50 MB` menjadi maksimal `1 MB` per file dan total folder `undo/` maksimal **`8 MB`** beserta pembersihan file yatim otomatis.
  - Menambahkan Windows `SetProcessWorkingSetSizeEx` working-set trimming saat siklus maintenance dan setelah idle reaper menutup child MCP, serta menurunkan default `read_cache_max_bytes` ke `2 MB`.
- **Ukuran Binary Rilis (`Cargo.toml`):**
  - Mengubah `[profile.release]` dari `lto = "thin"` ke `lto = "fat"` untuk mengecilkan ukuran binary rilis.
  - Versi workspace dinaikkan dari `0.6.3` ke `0.6.4`.

---

## [0.6.3] - 2026-12-21

### Ditambahkan
- **Windows Auto-Startup (Default ON, Dapat Dimatikan) + Tailscale Funnel Boot-Retry (`crates/omni-server/src/autostart.rs`, `tunnel.rs`, `scripts/install-autostart.ps1`):**
  - Default `TunnelConfig.expose` kini `"public"` (Tailscale Funnel) dengan `start_with_boot_retry` bertahap untuk menunggu service Tailscale siap setelah Windows boot.
  - CLI baru `gemini-omni autostart status|enable|disable`, endpoint Admin API `GET/PUT /api/system/autostart`, serta toggle langsung di Dasbor.
  - `scripts/install.ps1` otomatis mengaktifkan auto-startup Windows (dapat dilewati dengan `-NoAutostart`), membantu pemasangan Tailscale lewat `winget`, dan menghentikan instance lama sebelum upgrade agar bebas file lock.
- **System Tray Icon Universal + Menu Klik Kanan Exit (`crates/omni-server/src/tray.rs`):**
  - Aktif secara default di Windows (`features.tray_enabled = cfg!(windows)`) memakai logo universal Gemini Omni (`web/logo.png`, resize `32x32` RGBA) dengan Win32 message loop native.
  - Menu klik kanan menyediakan status aktif, **Buka Dashboard**, **Salin URL MCP Aktif**, dan **Exit / Hentikan Gemini Omni** (graceful shutdown + teardown tunnel + flush WAL + hapus `omni.pid`).
- **Setup Gemini (Add MCP Server) & Panduan Skill/Plugin Manual (`connect.rs`, `system_routes.rs`, `web/*`, `README*.md`):**
  - Target baru `ConnectTarget::Gemini` di CLI (`connect gemini`) dan tab pertama di Dashboard (`#tab-gateway`) untuk menyalin URL MCP Funnel siap tempel ke **Add MCP Server** di Gemini.
  - Endpoint `GET /api/skills/roots` serta panel panduan tambah Skill manual (`SKILL.md`) di `#tab-skills` dan Plugin/MCP manual (`mcp_servers.json` / `plugin.json`) di `#tab-tools`.
  - **Table List Content** di seluruh README dan panduan langkah demi langkah Tailscale + Funnel, Auto-Startup, Gemini MCP, serta Skill/Plugin manual.

### Diubah
- **Dashboard Control Plane Fokus (Tanpa Chat Agen Lokal):**
  - Menghapus seluruh UI, state, handler, dan CSS **Chat Agen Lokal** dari `web/index.html`, `web/app.js`, dan `web/style.css` agar Dashboard fokus pada kontrol Skill, Plugin/MCP, Tunnel/Autostart, Multi-Account, dan AI Gateway (Gemini, Claude Code, OpenCode, Codex, Cursor).
- Versi workspace dinaikkan dari `0.6.2` ke `0.6.3`.

---

## [0.6.2] - 2026-12-19

### Ditambahkan
- **Release Prebuilt Lintas OS & Installer Satu Baris (`.github/workflows/release.yml`, `scripts/install.ps1`, `scripts/install.sh`):**
  - Workflow GitHub Actions untuk membangun 5 artefak rilis (`windows-x86_64`, `macos-aarch64`, `macos-x86_64`, `linux-x86_64`, dan `linux-x86_64-headless`) beserta `SHA256SUMS.txt` saat tag `v*` di-push.
  - Installer PowerShell (`scripts/install.ps1`) dan POSIX `sh` (`scripts/install.sh`, executable `+x`) dengan verifikasi SHA256, pembersihan atribut karantina macOS, dan pelestarian `omni.db`, `config.json`, serta token lama saat upgrade.
  - `scripts/start.ps1` kini memprioritaskan `gemini-omni.exe` di folder root hasil ekstrak release sebelum fallback ke `target\release\gemini-omni.exe`.
- **Dokumentasi & Identitas Visual (`README*.md`, `assets/`):**
  - Pembaruan logo, banner, ikon MCP/tray, dan SVG arsitektur dark/light di 5 bahasa (`EN`, `ID`, `DE`, `FR`, `ES`).
  - Panduan lengkap setup MCP server/hub, tunnel jarak jauh (Tailscale Serve/Funnel & Cloudflare Quick Tunnel), *Quick Install* prebuilt, serta prompt AI agent yang memprioritaskan binary prebuilt (tanpa Rust).

### Diperbaiki
- **Dependensi Linker Linux (`.github/workflows/release.yml`, `README*.md`):** Menambahkan `libgbm-dev` untuk mengatasi error linking `unable to find library -lgbm` pada runner Ubuntu.
- **Stabilitas Subproses & CI (`omni-proc/src/supervisor.rs`, `omni-core/src/security.rs`, `tests/e2e_daemon.rs`):** Membatasi *pipe drain* saat keluar normal dan mempertahankan `PSMODULEPATH`, memisahkan literal dummy key tes agar tidak memicu *false positive* Secret Scanning, serta mengganti assertion versi *hardcode* di `e2e_daemon.rs` menjadi `omni_core::VERSION`.

---

## [0.6.1] - 2026-12-17

### Keamanan & Stabilitas (Hardening)
- **X-Forwarded-For Rightmost Extraction (`mcp.rs`):** Mengambil hop IP valid paling kanan saat peer TCP adalah loopback agar IP spoofing di sisi kiri tidak melewati `Fail2Ban` atau ikatan IP token `omni1.*`.
- **Rotasi Token Atomik & Live Scrubber Refresh (`state.rs`, `executor.rs`):** `AppState.scrubber` & `ToolExecutor.scrubber` memakai `Arc<RwLock<Arc<SecretScrubber>>>` yang langsung diperbarui saat `rotate_tokens_emergency()`, dengan penulisan atomik via `atomic_write_text` dan rollback aman.
- **Admin TOTP Fail-Closed (`admin/auth_routes.rs`):** Login dengan `admin.totp = true` kini menolak (`503 Service Unavailable`) bila `admin-totp.txt` hilang atau kosong.
- **Gateway `:8081` Fail-Closed Default (`gateway.rs`, `config.rs`, `connect.rs`):** Saat `gateway.api_keys` kosong, request ke `:8081` memverifikasi terhadap `mcp_token` (`secret-token.txt`), kecuali `gateway.allow_unauthenticated_localhost = true` diaktifkan eksplisit.
- **Panic-Free Request Handlers (`state.rs`, `admin/`, `mcp.rs`, `gateway.rs`, `tunnel.rs`, `auth.rs`):** Menambahkan helper lock anti-poison dan menghilangkan `.unwrap()`/`.expect()` di jalur HTTP handler utama.
- **EgressProxy Bounds (`proxy.rs`):** Menambahkan batas durasi `CONNECT_TUNNEL_TIMEOUT` (300 detik) pada tunnel `CONNECT` dan menolak request proxy plain-HTTP dengan `Transfer-Encoding` (`501 Not Implemented`).
- **Perbaikan Artefak `%SystemDrive%\` Windows (`supervisor.rs`):** Menambahkan `SYSTEMDRIVE` dan `PROGRAMDATA` ke `SAFE_KEYS` subproses.
- **Minimal Public `/health` (`mcp.rs`):** `/health` tanpa autentikasi hanya mengembalikan `status`, `version`, `transports`, dan `auth`; detail inventaris hanya dikembalikan bila terautentikasi.
- **Bounded `LoginLimiter` & Async Upload (`auth.rs`, `agent_loop.rs`):** Pemangkasan entri kedaluwarsa + batas maksimum `1024` key pada `LoginLimiter`; upload attachment memakai `tokio::fs`.

### Penyimpanan & Modularitas
- **SQLite Storage Hygiene (`db.rs`, `supervisor.rs`, `admin/system_routes.rs`):** Mengaktifkan `PRAGMA auto_vacuum = INCREMENTAL`, mendukung `POST /api/control/maintenance?vacuum=1`, memangkas baris terminal `jobs` (>7 hari, menyisakan 100 terbaru), entri `meta.revoked_jti:*` kedaluwarsa, serta file `logs/job_*.log` (>3 hari).
- **Pemutusan Siklus & Modularisasi (`omni-gemini/src/types.rs`, `omni-server/src/admin/`):** Memindahkan tipe inti ke modul leaf `types.rs` (0 siklus modul di `omni-gemini`) dan memecah `admin.rs` menjadi 7 submodul (`<= 540` LOC per file).
- **Deduplikasi Dependensi:** Menyelaraskan `base64` workspace ke `0.23`.

---

## [0.6.0] - 2026-12-16

### Ditambahkan
- **Connect Snippets & Client Launcher (`connect`, `launch`, `GET /api/connect/snippets`):**
  - Generator konfigurasi otomatis untuk **Claude Code**, **OpenCode**, **Codex**, dan **Cursor / Cline / Roo** dengan mode atomic `--write` + backup, pemilihan model otomatis dari katalog akun, serta redaksi secret default (`<REDACTED>`).
  - Subcommand `launch <target>` untuk menjalankan CLI AI langsung dengan environment `OPENAI_BASE_URL` / `ANTHROPIC_BASE_URL` dan bearer key lokal.
  - Panel **Connect Snippets** di tab Gateway API dengan selector target, toggle `Tampilkan secret` (reset otomatis saat pindah tab), context URL/model, dan tombol salin 1-klik.
- **Hardening Keamanan MCP, Token TTL (`omni1.*`), Fail2Ban & Idle Tunnel Watchdog:**
  - Generator bearer token sementara ber-HMAC (`omni1.<payload>.<sig>`) melalui CLI `mcp-token` dan `POST /api/security/mcp-token` lengkap dengan masa berlaku (TTL), cakupan (`readonly` / `full`), serta opsional pengikatan IP.
  - Proteksi Fail2Ban in-memory (`Fail2BanStore`) pada server MCP untuk memblokir IP dengan kegagalan autentikasi atau probe path berulang, disertai endpoint `GET /api/security/status` dan `POST /api/security/fail2ban/unban`.
  - Idle tunnel watchdog (`tunnel_idle_timeout_minutes`) untuk menghentikan tunnel publik secara otomatis saat tidak ada aktivitas MCP.
  - Panel **Generator Token MCP TTL** dan **Hardening, Fail2Ban & CDP** di tab Log & Pengaturan.
- **CDP Persistent Login & Auto-Renew Cookie (`cdp-login`):**
  - Profil browser Chromium persisten per akun untuk pembaruan cookie otomatis saat sesi kedaluwarsa, dengan pemantauan status profil dan cooldown di dashboard keamanan.

---

## [0.5.0] - 2026-12-13

### Ditambahkan
- **Lampiran File di Agen Otonom Lokal (`Chat Agen Lokal` & `/v1/agent/run`):**
  - Mendukung unggah dan pengiriman gambar (PNG, JPG, WebP, GIF, dll.) serta dokumen (PDF, PPT/PPTX, DOC/DOCX, XLS/XLSX, CSV, TXT, Markdown, JSON, kode, ZIP) hingga 6 file per pesan (maks. 15 MB/file, batas payload 32 MB).
  - Deteksi MIME otomatis berbasis *magic bytes* + ekstensi (`detect_file_mime`), unggah langsung ke Google Scotty (`upload_file_scotty`), penyimpanan aman sementara di `uploads/agent/` agar tool lokal agen dapat membaca/memproses file, serta pratinjau inline untuk file teks.
  - UI Chat Agen Lokal dilengkapi tombol lampirkan file, *drag & drop*, *paste* gambar dari clipboard, daftar chip file dengan ukuran & tombol hapus, serta tampilan lampiran pada riwayat chat.
- **Metrik RAM Detail (MB Sistem + MB Proses App):**
  - `/api/system` kini menyertakan `ram_used_mb`, `ram_total_mb`, `ram_free_mb`, dan `ram_used_gb` di samping `ram_pct` dan `daemon_rss_mb`.
  - Pill status di header menampilkan versi terbaru, pemakaian RAM sistem (`%` & `MB`), serta konsumsi memori proses Gemini Omni (`App XX MB`), dengan tooltip detail.
  - Kartu KPI **RAM Sistem** di dasbor kini menampilkan pemakaian sistem (MB/GB) dan konsumsi memori daemon (`App XX MB`).
- **Endpoint & Modal Changelog (`/api/changelog`):**
  - Klik pill versi di header dashboard untuk membuka riwayat perubahan langsung dari UI.

### Diubah
- Versi workspace dinaikkan dari `0.1.0` ke `0.5.0` dan disinkronkan di seluruh layanan (Admin UI, Gateway, MCP Server, dan klien `mcp_hub`).

---

## [0.4.0] - 2026-12-12

### Ditambahkan
- **Hardening Fase 5 & Cut-over Produksi:**
  - *SQLite WAL checkpointing* berkala dan saat shutdown untuk mencegah pertumbuhan file WAL.
  - *Graceful shutdown* otomatis untuk tunnel `cloudflared` dan `tailscale`.
  - Validasi batas multi-gambar di Gateway (`/v1/chat/completions` & `/v1beta/models/{model}:generateContent`, maks. 6 gambar).
  - Auto-switch routing berbasis kuota *realtime* antar akun di pool serta tombol refresh kuota manual di dashboard.

---

## [0.3.0] - 2026-12-10

### Ditambahkan
- **Multi-Akun Gemini Web & Telemetri Usage:**
  - Pool multi-akun dengan strategi `priority_failover`, `round_robin`, `pinned`, dan penanganan cooldown 429 otomatis.
  - Sinkronisasi katalog model dinamis per akun (Gemini 4 Hydrogen / Neon / Carbon + kontrol Thinking Level).
  - Tab **Usage** dengan grafik trafik 24 jam, filter rentang waktu/akun/status, dan ekspor CSV.
  - Ekstensi browser **Gemini Omni Cookie Sync v3.0.0** untuk *1-click push* cookie dan token sesi.

---

## [0.2.0] - 2026-12-06

### Ditambahkan
- **Hub Plugin MCP & Progressive Skill Discovery:**
  - Integrasi server MCP eksternal (termasuk mode cepat **REA Ringkas 17 tool** / **REA Penuh 263 tool** dan `rust-anything`).
  - Indeks `SKILL.md` berbasis SQLite FTS5 (`porter unicode61` + `trigram`) dengan pemanggilan `/nama-skill` di Chat Agen Lokal.
  - Dukungan tunnel Tailscale & Cloudflare Quick Tunnel untuk akses MCP jarak jauh yang terautentikasi.

---

## [0.1.0] - 2026-12-01

### Ditambahkan
- Rilis awal daemon statis Rust tunggal (`gemini-omni`) yang menyatukan Gateway API Gemini Web, Server MCP PC (62 tool lokal + sandbox keamanan), ProcessSupervisor, dan Dashboard Admin offline-first.
