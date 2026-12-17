# PRD & MVP Roadmap: Gemini Omni `v0.6.1` — Security Hardening, Storage Hygiene & Structural Modularity

**Target Rilis:** `gemini-omni v0.6.1` (hardening & stabilization release pasca `v0.6.0`)  
**Workspace:** `<workspace>` (Rust Edition 2024 — 7 crate workspace, ~32.356 LOC + Web Dashboard + Extension)  
**Dasar Dokumen:** Hasil audit arsitektur, keamanan, beban, dan kualitas kode (`architect-review`, `ponytail-audit`, `security-auditor`) per `2026-12-16` setelah rilis `v0.6.0` (`3ace611`).

---

## 1. Ringkasan Eksekutif & Threat Model

`gemini-omni v0.6.0` sudah memiliki fondasi yang solid: DAG 7 crate bersih, zero SQL string interpolation, zero bind `0.0.0.0`, DNS-pinned `EgressProxy`, CSRF + `HttpOnly; SameSite=Strict` pada Admin SPA, serta hanya 2 blok `unsafe` di seluruh workspace (`GetProcessMemoryInfo` Win32).

Namun, karena port MCP (`:8767`) diekspos ke internet publik melalui Tailscale Funnel dan daemon berjalan kontinu berhari-hari di Windows, audit mengidentifikasi **11 temuan konkret** (**5 Must Fix**, **5 Should Fix**, **1 Nice to Have**) yang berisiko terhadap keamanan autentikasi publik, stabilitas runtime, pertumbuhan penyimpanan `omni.db`, serta kemudahan pemeliharaan jangka panjang:

1. **Public Auth Boundary:** `X-Forwarded-For` leftmost dapat dipalsukan untuk melewati `Fail2Ban` dan IP-bound `omni1.` TTL token; TOTP admin bersifat *fail-open*; gateway `:8081` terbuka jika `api_keys` kosong.
2. **Runtime & Secret Resilience:** `rotate_tokens_emergency()` tidak memperbarui `SecretScrubber` dan menulis file token non-atomik; `panic = "abort"` dikombinasikan dengan puluhan `.expect()`/`.unwrap()` di HTTP handler; subproses Windows memicu artefak folder literal `%SystemDrive%\` karena `SYSTEMDRIVE` hilang dari `SAFE_KEYS`.
3. **Network & Storage Hygiene:** `EgressProxy` tidak membatasi durasi `CONNECT` dan meneruskan header `Transfer-Encoding: chunked` tanpa body; `omni.db` berukuran `46,54 MB` dengan `27,78 MB` (*59,7%*) freelist kosong plus tabel `jobs` dan `meta.revoked_jti:*` yang tidak pernah dipangkas.
4. **Maintainability & Testing:** `admin.rs` membengkak ke `2.302` LOC (kohesi `0.11`), 4 siklus modul di `omni-gemini`, dan 9 dari 12 file `omni-server/src/` belum memiliki unit test lokal.

### Non-Goals
* Tidak mengubah kontrak API publik yang sudah berjalan pada `/mcp`, `/sse`, `/v1/chat/completions`, `/v1/messages`, `/v1beta/models`, atau Admin SPA.
* Tidak menambah fitur baru di luar remediasi 11 temuan audit.
* Tidak merombak tampilan UI Dashboard atau menambah dependensi crate berat (target idle RAM tetap `~18–28 MB`).

---

## 2. Daftar Kebutuhan Fungsional & Non-Fungsional (Epics)

### Epic 1 — Public MCP, Admin & Gateway Auth Hardening (Temuan #1, #3, #4, #8)
* **FR-1.1 (XFF Rightmost Extraction — Temuan #1):**
  * Lokasi: `crates/omni-server/src/mcp.rs:L88-102` (`extract_client_ip`).
  * Saat peer TCP adalah loopback (`127.0.0.1` / `::1`), parsing `X-Forwarded-For` harus mengambil **IP valid paling kanan** (`rsplit(',')`) yang ditambahkan oleh reverse proxy lokal (Tailscale Funnel / Cloudflared), bukan IP pertama (`split(',').next()`).
  * Wajib lulus unit test multi-hop: `"1.2.3.4, 203.0.113.10"` → `"203.0.113.10"`, dan nilai non-IP/spoofed tetap fallback aman.
* **FR-1.2 (Atomic Token Rotation & Live Scrubber Refresh — Temuan #3):**
  * Lokasi: `crates/omni-server/src/state.rs:L33, L58, L378-393` & `crates/omni-tools/src/executor.rs`.
  * Ubah `AppState.scrubber` (dan referensi di `ToolExecutor`) menjadi `Arc<RwLock<Arc<SecretScrubber>>>` sehingga `rotate_tokens_emergency()` langsung membangun ulang `SecretScrubber` dengan token MCP & admin yang baru.
  * Ganti `let _ = std::fs::write(...)` dengan `atomic_write_text(...)` dan ubah tanda tangan `rotate_tokens_emergency(&self) -> Result<(), String>` agar kegagalan tulis disk terdeteksi sebelum mutasi state memori.
* **FR-1.3 (Admin TOTP Fail-Closed — Temuan #4):**
  * Lokasi: `crates/omni-server/src/admin.rs:L295-309`.
  * Jika `cfg.admin.totp == true`, kegagalan membaca `admin-totp.txt` atau isi file kosong/invalid wajib **menolak login** (HTTP `503 Service Unavailable` atau `401 Unauthorized` dengan pesan eksplisit), tidak boleh melewati verifikasi TOTP.
* **FR-1.4 (Gateway `:8081` Fail-Closed Default — Temuan #8):**
  * Lokasi: `crates/omni-server/src/gateway.rs:L52-56` & `crates/omni-core/src/config.rs`.
  * Saat `cfg.gateway.api_keys` kosong, `check_api_key()` jatuh ke verifikasi terhadap `mcp_token` (`secret-token.txt`), kecuali flag eksplisit `gateway.allow_unauthenticated_localhost = true` diaktifkan oleh pengguna (default `false`, kompatibel mundur untuk opt-in lokal).

---

### Epic 2 — Process Supervision, Panic Safety & Egress Proxy Bounds (Temuan #2, #5, #7)
* **FR-2.1 (Fix Windows `%SystemDrive%\` Subprocess Artifact — Temuan #2):**
  * Lokasi: `crates/omni-proc/src/supervisor.rs:L93-125` (`filter_subprocess_env`).
  * Tambahkan `"SYSTEMDRIVE"` dan `"PROGRAMDATA"` ke `SAFE_KEYS` agar subproses Windows tidak pernah mengekspansi `%SystemDrive%` menjadi string kosong dan membentuk folder literal `%SystemDrive%\`.
* **FR-2.2 (Panic-Free Request Handlers — Temuan #5):**
  * Lokasi: `crates/omni-server/src/{state,admin,mcp,gateway,tunnel}.rs` (`Cargo.toml:L71` menggunakan `panic = "abort"`).
  * Tambahkan helper akses lock anti-poison di `AppState` (`config_snapshot()`, `admin_token_value()`, `mcp_token_value()` memakai `.unwrap_or_else(|e| e.into_inner())`).
  * Ganti seluruh `.unwrap()` pada `HeaderValue::from_str(...)` dan `serde_json::to_string_pretty(...)` di handler HTTP dengan mapping error HTTP `500` yang aman.
* **FR-2.3 (EgressProxy CONNECT Timeout & Chunked Rejection — Temuan #7):**
  * Lokasi: `crates/omni-egress/src/proxy.rs:L15, L200-214, L257, L291-334`.
  * Bungkus `tokio::io::copy_bidirectional` pada metode `CONNECT` dengan batas durasi (`CONNECT_TUNNEL_TIMEOUT`, mis. 300 detik) agar 64 permit semaphore tidak pernah terkunci permanen oleh koneksi macet.
  * Tolak request plain-HTTP proxy yang membawa `Transfer-Encoding` (`has_te == true`) dengan `501 Not Implemented` daripada meneruskan header tanpa body ke upstream.

---

### Epic 3 — SQLite Storage Hygiene & Log Retention (Temuan #6)
* **FR-3.1 (Reclaim Freelist `omni.db` — 27,78 MB):**
  * Lokasi: `crates/omni-core/src/db.rs:L168-220`.
  * Terapkan `PRAGMA auto_vacuum = INCREMENTAL;` pada inisialisasi DB baru, serta sediakan jalur migrasi/perintah pemeliharaan satu kali `VACUUM` saat `auto_vacuum != 2` (atau lewat endpoint `/api/control/maintenance?vacuum=1`) untuk mereklamasi `7.111` halaman freelist (`27,78 MB` dari `46,54 MB`).
* **FR-3.2 (Compaction `jobs` & `revoked_jti:*`):**
  * Perluas `OmniDb::maintenance_compact()` agar:
    * Menghapus baris tabel `jobs` berstatus terminal yang lebih tua dari `7` hari (sambil menyisakan minimal 100 baris terbaru).
    * Menghapus entri tabel `meta` berpola `revoked_jti:%` yang timestamp-nya lebih tua dari TTL sesi admin maksimum (mis. 24 jam).
    * Menjalankan `PRAGMA incremental_vacuum(256);` dan `PRAGMA wal_checkpoint(TRUNCATE);`.
* **FR-3.3 (Auto-Prune `logs/job_*.log`):**
  * Lokasi: `crates/omni-proc/src/supervisor.rs` + dipanggil dari `AppState::run_maintenance_compact()`.
  * Hapus otomatis file `logs/job_*.log` yang lebih tua dari 3 hari (kecuali job yang masih berjalan) agar folder `logs/` tidak menumpuk ratusan file.

---

### Epic 4 — Modular Architecture & Unit Test Coverage (Temuan #9, #10)
* **FR-4.1 (Putus 4 Siklus Modul di `omni-gemini`):**
  * Lokasi: `crates/omni-gemini/src/{catalog,cookies,models,protocol,multimodal}.rs`.
  * Ekstrak struct data murni (DTO model, tier, catalog snapshot, cookie descriptor) ke modul leaf baru `crates/omni-gemini/src/types.rs` tanpa dependensi balik ke modul lain, lalu re-export dari `lib.rs` agar kompatibel 100%.
* **FR-4.2 (Modularisasi `admin.rs` — 2.302 LOC → Folder `admin/`):**
  * Lokasi: `crates/omni-server/src/admin.rs` → `crates/omni-server/src/admin/`:
    * `mod.rs` (router, security headers, static assets, auth middleware)
    * `auth_routes.rs` (login, logout, me, TOTP, tokens)
    * `accounts_routes.rs` (accounts CRUD, sync, verify-all, usage)
    * `gateway_routes.rs` (gateway status, routing, models, cookies, agent chat)
    * `security_routes.rs` (approvals, fail2ban, access scope, audit, undo)
    * `system_routes.rs` (config, maintenance, jobs, plugins, custom MCP, tunnel, connect snippets)
* **FR-4.3 (Unit Test Terisolasi `omni-server`):**
  * Tambahkan blok `#[cfg(test)]` lokal di `mcp.rs`, `admin/` (auth), `auth.rs`, `gateway.rs`, `supervisor.rs`, dan `proxy.rs` yang mencakup setiap edge-case temuan #1–#8.

---

### Epic 5 — Hardening Minor, Async I/O & Dependency Hygiene (Temuan #11)
* **FR-5.1 (Minimal Public `/health`):**
  * Lokasi: `crates/omni-server/src/mcp.rs:L420-470`.
  * Kembalikan payload ringkas (`status`, `version`, `transports`, `auth`) untuk `/health` publik tanpa auth; informasi inventaris (`tools`, `active_jobs`, `platform`, `public_url`) hanya dikembalikan jika request terautentikasi atau lewat Admin API `:8768`.
* **FR-5.2 (Async Upload Attachment):**
  * Lokasi: `crates/omni-server/src/agent_loop.rs:L182, L200`.
  * Ganti `std::fs::create_dir_all` dan `std::fs::write` menjadi `tokio::fs::create_dir_all` dan `tokio::fs::write` agar tidak memblokir worker thread Tokio saat upload file besar.
* **FR-5.3 (`LoginLimiter` Map Pruning):**
  * Lokasi: `crates/omni-server/src/auth.rs:L140-162`.
  * Tambahkan pembersihan entri kedaluwarsa (`retain`) dan batas maksimum key pada `LoginLimiter` agar memori tetap terikat (*bounded*).
* **FR-5.4 (Dependency Deduplication — Optional Minor Bump):**
  * Evaluasi penyelarasan `sha1`/`sha2` (`0.10` vs `0.11`) dan `base64` (`0.22` vs `0.23`) pada `Cargo.toml` bila seluruh crate dependen sudah kompatibel tanpa mematahkan kompilasi.

---

## 3. MVP & Wave Execution Plan (+ Quality Gate per Wave)

Setiap Wave wajib melewati **4 Quality Gate** sebelum lanjut ke Wave berikutnya:
1. **Audit:** Cek keamanan, edge-case, zero `.unwrap()`/`.expect()` baru di path request, zero breaking change.
2. **QA:** `cargo test --workspace` (atau targeted crate tests + `e2e_daemon`), `cargo clippy --workspace --all-targets`.
3. **Upgrade Graph:** Jalankan `graphify . --update` untuk sinkronisasi `graphify-out/graph.json` & `GRAPH_REPORT.md`.
4. **Memory Sync:** Simpan ringkasan keputusan & hasil QA ke Supermemory (`repo_test__366ab9592a379210`) tanpa secret.

### Wave 1 — **MVP (Emergency Security & Stability Patch)**
*Fokus: Menutup seluruh celah keamanan publik & bug harian tertinggi dengan perubahan seminimal mungkin (Prinsip Ponytail).*
* **Scope:** Temuan **#1** (`mcp.rs` XFF rightmost), **#2** (`supervisor.rs` `SYSTEMDRIVE`/`PROGRAMDATA`), **#3** (`state.rs` live scrubber refresh + `atomic_write_text`), **#4** (`admin.rs` TOTP fail-closed).
* **Target File:**
  * `crates/omni-server/src/mcp.rs`
  * `crates/omni-proc/src/supervisor.rs`
  * `crates/omni-server/src/state.rs`
  * `crates/omni-tools/src/executor.rs`
  * `crates/omni-server/src/admin.rs`
* **Definisi Selesai (MVP Done):** Semua 4 bug/celah tertutup + minimal 6 unit test baru hijau + `e2e_daemon` hijau + binary release dapat menggantikan daemon produksi tanpa mengubah `config.json`.

### Wave 2 — **Runtime Resilience, Proxy Bounds & Storage Reclamation**
*Fokus: Menghilangkan risiko crash daemon, deadlock proxy egress, akses gateway tanpa kunci, dan pembengkakan `omni.db`/`logs/`.*
* **Scope:** Temuan **#5** (poison-safe locks & hapus `.unwrap()` handler), **#6** (`omni.db` incremental vacuum + prune `jobs`/`revoked_jti:*` + auto-prune `logs/job_*.log`), **#7** (`EgressProxy` timeout `CONNECT` + reject chunked), **#8** (gateway `:8081` fail-closed default).
* **Target File:**
  * `crates/omni-core/src/db.rs`, `crates/omni-core/src/config.rs`
  * `crates/omni-egress/src/proxy.rs`
  * `crates/omni-proc/src/supervisor.rs`
  * `crates/omni-server/src/{state,admin,mcp,gateway,tunnel}.rs`
* **Definisi Selesai:** Ukuran `omni.db` menyusut dari `46,54 MB` ke `~18–20 MB`, 0 `.unwrap()` di path HTTP handler utama, dan tes proxy chunked/timeout lulus.

### Wave 3 — **Structural Refactor & Polish**
*Fokus: Menurunkan kopling arsitektur dan merapikan hygiene jangka panjang.*
* **Scope:** Temuan **#9** (`omni-gemini/src/types.rs` memutus 4 siklus + pecah `admin.rs` ke `admin/`), **#10** (lengkapi unit test lokal `omni-server`), **#11** (`/health` publik ringkas, `tokio::fs` upload di `agent_loop.rs`, pruning `LoginLimiter`, evaluasi dedup crate kripto).
* **Target File:**
  * `crates/omni-gemini/src/{types,catalog,cookies,models,protocol,multimodal,lib}.rs`
  * `crates/omni-server/src/admin/*.rs`
  * `crates/omni-server/src/{mcp,agent_loop,auth}.rs`
  * `Cargo.toml`, `CHANGELOG.md`
* **Definisi Selesai:** `GRAPH_REPORT.md` menunjukkan `0` siklus modul di `omni-gemini`, kohesi modul `admin/` meningkat, seluruh workspace test & clippy bersih, rilis ditag `v0.6.1`.

---

## 4. Matriks Verifikasi & Kriteria Penerimaan (Acceptance Criteria)

| # | Temuan | Wave | Verifikasi Otomatis / Manual | Metrik Sukses |
|---|---|---|---|---|
| 1 | XFF spoofing (`mcp.rs`) | W1 (MVP) | Unit test `extract_client_ip` multi-hop + `e2e_daemon` Fail2Ban | IP paling kanan diambil; spoofed left IP tidak melewati Fail2Ban |
| 2 | `%SystemDrive%` hilang (`supervisor.rs`) | W1 (MVP) | Unit test `filter_subprocess_env` | `SYSTEMDRIVE` & `PROGRAMDATA` diteruskan; 0 folder `%SystemDrive%` baru |
| 3 | Scrubber & write rotasi (`state.rs`) | W1 (MVP) | Unit test `rotate_tokens_emergency` | Token baru langsung disensor `SecretScrubber`; penulisan atomik via `atomic_write_text` |
| 4 | TOTP fail-open (`admin.rs`) | W1 (MVP) | Unit test login dengan `totp=true` & file hilang | Login ditolak (`503`/`401`), tidak menerbitkan JWT |
| 5 | Panic-prone `.expect`/`.unwrap` | W2 | `grep` non-test `.unwrap()` di `omni-server/src` + unit test | 0 `.unwrap()` di HTTP handler; lock poison tidak memicu abort |
| 6 | `omni.db` freelist & retensi | W2 | Cek `PRAGMA freelist_count` + unit test `maintenance_compact` | `omni.db` turun dari `46,54 MB` ke `<22 MB`; `jobs` & `revoked_jti:*` terpangkas |
| 7 | `EgressProxy` chunked & timeout | W2 | Unit test `proxy.rs` (chunked HTTP & idle CONNECT) | Request chunked mendapat `501`/`400`; `CONNECT` lepas permit saat timeout |
| 8 | Gateway `:8081` fail-open | W2 | Unit test `check_api_key` saat `api_keys` kosong | Request tanpa key ditolak `401`; key cocok `secret-token` diterima |
| 9 | Siklus `omni-gemini` & `admin.rs` | W3 | `graphify . --update` → cek `GRAPH_REPORT.md` | 0 siklus di `omni-gemini`; tidak ada file `admin/*.rs` > 600 LOC |
| 10 | Celah unit test `omni-server` | W3 | `cargo test -p omni-server --lib` | Modul `mcp`, `admin`, `auth`, `gateway` masing-masing punya unit test lokal |
| 11 | `/health`, `tokio::fs`, `LoginLimiter` | W3 | `GET /health` tanpa auth + unit test `LoginLimiter` | `/health` publik minimal; upload non-blocking; map `LoginLimiter` bounded |

---

## 5. Catatan Operasional Windows & Disk Budget
* Hindari menjalankan `cargo test` penuh berulang kali sebelum perubahan selesai jika ingin menjaga `target\debug` tetap ramping; gunakan `cargo test -p <crate>` secara terfokus per Wave lalu bersihkan `target\debug` setelah cutover rilis (`scripts/cutover-to-prod.ps1`).
* Seluruh pembaruan memori (Supermemory / `memory.md`) **dilarang** mengandung nilai mentah `secret-token.txt`, `admin-token.txt`, `admin-totp.txt`, atau `cookies.json`.
