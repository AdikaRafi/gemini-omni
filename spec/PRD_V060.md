# PRD & MVP Roadmap: Gemini Omni `v0.6.0` — Tri-Protocol Gateway, Zero-Trust MCP & Autonomous Resilience

**Target Rilis:** `gemini-omni v0.6.0` (upgrade dari `v0.5.0`)  
**Workspace:** `E:\Test\gemini-omni` (Rust Edition 2024 — 7 crate workspace + Web Dashboard + Extension v3.0.0)  
**Objektif Utama:** Mengadopsi seluruh keunggulan arsitektur hasil audit REA terhadap `xsser/agx` tanpa mengorbankan keunggulan native Rust, SQLite WAL, 62+ tool PC lokal, dan jejak RAM rendah milik `gemini-omni`.

---

## 1. Ringkasan Eksekutif & Tujuan Produk

`gemini-omni v0.5.0` telah unggul sebagai daemon PC & gateway multi-akun berbasis Rust (SQLite WAL, kuota real-time, lampiran multimodal Scotty, hub MCP/REA, Chat Agen Lokal). Terdapat 6 celah fungsional yang menjadi sasaran rilis `v0.6.0`:

1. **Belum ada endpoint Anthropic `/v1/messages`** dan belum ada pemisahan kanal *thinking/reasoning* (`reasoning_content` / `thinking_delta`).
2. **Sintesis tool-calling masih memakai pagar statis** (```` ```tool_call ````), rentan bocor saat konten mengandung backtick dan belum otomatis pulih dari *stream stall* atau jebakan `?code_reference`.
3. **Keamanan MCP publik masih berbasis master token statis** tanpa token TTL ber-HMAC, Fail2Ban IP, atau 404 senyap anti-fingerprint.
4. **Pembaruan cookie masih bergantung pada ekstensi browser aktif / paste manual**, belum memiliki *fallback* perpanjangan otomatis via CDP *headless*.
5. **Integrasi IDE/CLI (Claude Code, OpenCode, Codex, Cursor, Antigravity)** masih manual, belum ada *connector* 1-perintah, *isolated launcher*, maupun *subagent relay generator*.

### Non-Goals
* Tidak mengganti Web Dashboard (`web/`) dengan Terminal TUI—Dashboard tetap menjadi kontrol utama yang ringkas (*icon-first*, anti-overflow).
* Tidak menambah dependensi eksternal berat (seluruh fitur dibangun di atas crate yang sudah ada di `Cargo.toml`: `axum`, `reqwest`, `hmac`, `sha2`, `tokio-tungstenite`, `rusqlite`, `clap`, `win32job`).
* Tidak memutus kompatibilitas mundur endpoint eksisting (`/v1/chat/completions`, `/v1/responses`, `/v1beta/models/*`, `/v1/agent/run`, dan ekstensi v3.0.0).

---

## 2. Product Requirements Document (PRD)

### Epic 1 — Ekstraksi Thinking Stream & Effort Suffix Model
* **FR-1.1:** `crates/omni-gemini/src/graphql_chat.rs` mengekstrak *thought* dan *thought header* dari seluruh variasi field hulu (`thinkingState`, `thoughtSteps`, `thoughtBlocks`, `structuredThought`, `structuredThoughtSteps`, `thoughts`, `remyModelThoughtSummary`, `modelThoughtSummary`, `thoughtHeader`/`thoughtBody`/`thoughtSnippet`) dan menghitung delta inkremental tanpa duplikasi.
* **FR-1.2:** Tambah varian `StreamEvent::Thought(String)` di `crates/omni-gemini/src/provider.rs`.
* **FR-1.3:** `crates/omni-gemini/src/models.rs` mendukung pemisahan suffix level berpikir langsung dari ID model (`-low`, `-medium`, `-high`, `-xhigh`, `-max`) tanpa harus mengirim header khusus.
* **FR-1.4:** Endpoint OpenAI `/v1/chat/completions` mengirim `delta.reasoning_content` (streaming) dan `message.reasoning_content` (non-streaming); endpoint Google `/v1beta` mengirim part dengan `"thought": true` saat `includeThoughts` aktif.

### Epic 2 — Tri-Protocol Gateway: Anthropic Messages API
* **FR-2.1:** Tambah rute `POST /v1/messages`, `POST /messages`, `POST /v1/messages/count_tokens`, dan `POST /messages/count_tokens` di `crates/omni-server/src/gateway.rs`.
* **FR-2.2:** Autentikasi mendukung header `x-api-key` dan `Authorization: Bearer` menggunakan konfigurasi `gateway.api_keys`.
* **FR-2.3:** Terjemahkan format request Anthropic secara penuh: `system` (string/array), `messages` (`text`, `image` base64/URL → Scotty upload maks. 6 gambar), `tool_use`, `tool_result`, `tools`, `tool_choice` (`auto`/`any`/`tool`/`none`), dan `thinking.budget_tokens` → pemetaan level usaha Gemini (`low`/`medium`/`high`/`max`).
* **FR-2.4:** State machine SSE Anthropic penuh: `message_start` → `content_block_start` (`thinking`, `text`, `tool_use`) → `content_block_delta` (`thinking_delta`, `text_delta`, `input_json_delta`) → `content_block_stop` → `message_delta` (`stop_reason`: `end_turn` | `tool_use`) → `message_stop`.
* **FR-2.5:** `/v1/messages/count_tokens` mengembalikan estimasi token lokal (`{"input_tokens": N}`) tanpa memanggil hulu Google.

### Epic 3 — Tool-Calling Synthesis Ber-Nonce & Anti-Drift/Stall Recovery
* **FR-3.1:** `crates/omni-gemini/src/tools_codec.rs` menghasilkan nonce acak 8 karakter hex per permintaan (`<omni_call_{nonce}>...</omni_call_{nonce}>`) untuk membungkus pemanggilan tool di prompt sistem dan parser respons (dengan kompatibilitas *fallback* untuk format lama jika dibutuhkan internal agent).
* **FR-3.2:** Upgrade `StreamingToolFilter` menjadi *zero-leak streaming parser* yang menahan potongan parsial `<omni_call_` dan *dangling code fence* di batas chunk seukuran 1 byte sekalipun, serta mendukung multi-tool call paralel.
* **FR-3.3:** Tambah `strip_builtin_code_exec_tail()` untuk mendeteksi dan memotong blok ```` ```<lang>?code_reference ```` yang memicu *stall* internal di Gemini Web.
* **FR-3.4:** Tambah *stream stall watchdog* (default `35s`) dan detektor *tool drift* (`code_exec_trap`, `malformed_tool_json`, `stream_stall`, `empty_tool_turn`) dengan maksimal 1x *auto-retry* korektif sebelum mengembalikan error terstruktur sesuai protokol.

### Epic 4 — Zero-Trust Public MCP Hardening
* **FR-4.1 (Stateless HMAC TTL Token):** Penerbitan & validasi token pendek `omni1.<b64url_json>.<b64url_hmac_sha256>` di `crates/omni-core/src/security.rs` dengan klaim `exp`, `scope` (`full` | `readonly`), dan opsional `ip` binding.
* **FR-4.2 (Query-Token Guard):** Di `crates/omni-server/src/mcp.rs`, `?token=` / `?access_token=` secara default hanya menerima token sementara `omni1.` (master token ditolak di query string kecuali flag kompatibilitas `mcp_allow_legacy_query_master_token` diaktifkan eksplisit).
* **FR-4.3 (Fail2Ban Sliding Window):** Blokir IP sumber selama `15 menit` setelah `5` kegagalan path/auth dalam jendela `5 menit` (batas memori maks. `4096` entri IP; hanya mempercayai `X-Forwarded-For` jika peer adalah loopback `127.0.0.1` / `::1`).
* **FR-4.4 (Silent 404 & Strict Origin/Host):** Path tak dikenal mengembalikan HTTP `404` bertubuh kosong tanpa header identifikasi; validasi `Host` & `Origin` ketat (tolak *cross-origin* browser tak terdaftar).
* **FR-4.5 (Idle Tunnel Watchdog & Readonly Enforcement):** Opsi `tunnel_idle_timeout_minutes` di `crates/omni-server/src/tunnel.rs` agar tunnel otomatis berhenti saat menganggur, dan enforce `scope=readonly` di `handle_mcp_rpc` untuk menolak tool mutating.
* **FR-4.6 (CLI & Dashboard):** Subcommand `gemini-omni mcp-token --ttl 30m --scope readonly` dan kontrol ringkas di Dashboard (`web/app.js`) untuk cetak token TTL + lihat/unban IP Fail2Ban.

### Epic 5 — Fallback Headless CDP Cookie Auto-Renewal
* **FR-5.1:** Tambah modul `crates/omni-gemini/src/cdp_renew.rs` (memanfaatkan `tokio-tungstenite` & deteksi binary Chromium).
* **FR-5.2:** Profil CDP terisolasi per akun di `<data_dir>/cdp-profiles/<account_id>` dengan peluncuran `--remote-debugging-port=0 --remote-debugging-address=127.0.0.1` (alokasi port atomik oleh kernel, dibaca dari file `DevToolsActivePort` untuk mencegah TOCTOU).
* **FR-5.3:** Subcommand `gemini-omni cdp-login --account <id>` membuka jendela login sekali pakai; setelah berhasil, *cookies* `.google.com` diekstrak via CDP `Network.getAllCookies` dan disimpan ke SQLite.
* **FR-5.4:** Saat `GeminiWebClient::stream_generate` menerima `401`/`403` dan akun memiliki profil CDP terikat, jalankan perpanjangan latar belakang `--headless=new` (dengan *single-flight lock* per akun dan *cooldown* kegagalan 10 menit), lalu simpan cookie segar ke SQLite dan lanjutkan retry.

### Epic 6 — IDE/CLI Connectors, Isolated Launchers & Subagent Relay Generator
* **FR-6.1 (`gemini-omni connect`):** Subcommand CLI + endpoint admin `GET /api/connect/snippets` untuk menghasilkan dan menulis/mencabut konfigurasi secara atomik (`--write`, `--remove`, `--show-secrets`) untuk **OpenCode**, **Codex CLI**, **Cursor/Cline/Roo**, dan **Claude Code**.
* **FR-6.2 (`gemini-omni launch`):** Subcommand `gemini-omni launch <claude|agy>` yang meluncurkan CLI target dengan variabel lingkungan terisolasi (`ANTHROPIC_BASE_URL`, `ANTHROPIC_API_KEY`, `OPENAI_BASE_URL`) tanpa memodifikasi `settings.json` global.
* **FR-6.3 (Subagent Relay Generator):** `gemini-omni relay install [--target antigravity|claude]` membaca `ModelCatalogStore` live tiap akun dan menghasilkan file agen/skill ringan (`flash_lite` / `haiku`) plus preset model sesuai tier akun aktif.
* **FR-6.4 (Dashboard Quick-Connect):** Panel ringkas (*icon-first*, bebas *text overflow*) di Dashboard Web untuk 1-klik salin snippet, generate token TTL, dan cek status CDP/Fail2Ban.

---

## 3. MVP & Wave Execution Plan (+ Quality Gate per Wave)

Setiap Wave wajib melewati 4 gerbang sebelum lanjut ke Wave berikutnya:
1. **Audit** (keamanan, error handling, edge-case, zero unwrap berbahaya, kompatibilitas mundur).
2. **QA** (`cargo test --workspace`, unit test khusus Wave, `cargo clippy` / cek warning).
3. **Upgrade Graph** (rebuild / update indeks `.codegraph` dan/atau `graphify-out`).
4. **Supermemory & ProjectMem** (simpan keputusan arsitektur & ringkasan progres tanpa secret).

### Wave 1 (MVP Core): Tri-Protocol Gateway, Thinking Stream & Nonce Anti-Drift
- `crates/omni-gemini/src/graphql_chat.rs`
- `crates/omni-gemini/src/provider.rs`
- `crates/omni-gemini/src/models.rs`
- `crates/omni-gemini/src/tools_codec.rs`
- `crates/omni-server/src/gateway.rs`

### Wave 2 (Security & Resilience): Zero-Trust Public MCP & Headless CDP Renewal
- `crates/omni-core/src/config.rs`
- `crates/omni-core/src/security.rs`
- `crates/omni-server/src/mcp.rs`
- `crates/omni-server/src/tunnel.rs`
- `crates/omni-gemini/src/cdp_renew.rs`
- `crates/omni-server/src/accounts.rs`, `crates/omni-server/src/state.rs`

### Wave 3 (Ecosystem, DX & Dashboard): CLI Connectors, Launchers, Relay & UI Polish
- `crates/omni-server/src/connect.rs`
- `crates/omni-server/src/lib.rs`
- `crates/omni-server/src/admin.rs`
- `web/index.html`, `web/app.js`, `web/style.css`
- `Cargo.toml`, `CHANGELOG.md`, `README.md`
