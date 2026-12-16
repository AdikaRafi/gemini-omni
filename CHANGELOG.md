# Changelog

Semua perubahan penting pada **Gemini Omni** dicatat di sini.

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
