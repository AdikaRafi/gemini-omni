<p><img src="web/logo.png" alt="Gemini Omni" width="72"></p>

# Gemini Omni

Daemon Rust tunggal yang menggabungkan Gateway API Gemini Web, Server MCP PC dengan proteksi akses, Dashboard Admin lokal beserta Chat Agen Otonom, dan indeks skill `SKILL.md` berbasis SQLite FTS5.

---

## 1. Ringkasan 3 Layanan

Saat dijalankan, `gemini-omni` membuka tiga layanan lokal secara bersamaan:

| Layanan | Alamat / Port | Fungsi Utama |
| :--- | :--- | :--- |
| **LLM Gateway (Gemini 4)** | `http://127.0.0.1:8081` | API lokal kompatibel OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`) dan Google Gemini (`/v1beta/models`, `/v1/agent/run`) dengan pool multi-akun, failover 429/401, dan lampiran gambar (maks. 6 gambar/request). |
| **PC MCP Server + Tunnel** | `http://127.0.0.1:8767` | Endpoint MCP Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`), dan `/health` untuk menghubungkan tool PC serta plugin eksternal ke Google Gem atau klien MCP lain. |
| **Dashboard & Chat Agen Lokal** | `http://127.0.0.1:8768` | Antarmuka web lokal (terikat ke `127.0.0.1` saja) untuk mengelola multi-akun & routing, monitor usage/limit, plugin, skill, izin akses PC, approval, snapshot undo, dan Chat Agen Otonom. |

---

## 2. Instalasi, Build, dan Kontrol Daemon

Pastikan Rust toolchain (`cargo`) sudah terpasang di Windows. Jalankan perintah berikut dari direktori root proyek:

### Build Binary Release

```powershell
cargo build --release
```

Binary akan dibuat di `target\release\gemini-omni.exe`.

### Menjalankan Server (Detached)

```powershell
# Jalankan lokal saja (tanpa tunnel)
.\scripts\start.ps1

# Atau jalankan langsung dengan Tailscale Funnel (HTTPS publik permanen)
.\scripts\start.ps1 -Tunnel tailscale -Expose public

# Atau jalankan dengan Cloudflare Quick Tunnel (URL HTTPS sementara)
.\scripts\start.ps1 -Tunnel cloudflare
```

### Cek Status & Penggunaan RAM

```powershell
.\scripts\start.ps1 -Status
```

Perintah ini menampilkan PID, pemakaian memori (RSS), status `/health` MCP, serta URL tunnel aktif jika ada.

### Mematikan Server

```powershell
.\scripts\start.ps1 -Stop
```

Saat shutdown (`Ctrl+C` atau `-Stop`), daemon otomatis menutup tunnel anak (`cloudflared`/`tailscale`) secara bersih dan menjalankan `PRAGMA wal_checkpoint(TRUNCATE);` pada `omni.db`.

### Tuning Runtime & Maintenance Memori

- **`server.worker_threads` (`config.json`):** Mengatur jumlah worker thread runtime Tokio (default `2`, menjaga idle RSS tetap rendah).
- **Maintenance On-Demand (`POST /api/control/maintenance`):** Memangkas log usage kadaluarsa, mengompak baris lama (`audit_events`, `context_blobs`, `jobs` >7 hari, `revoked_jti:*` kadaluarsa, `logs/job_*.log` >3 hari), menjalankan `PRAGMA incremental_vacuum(256); PRAGMA wal_checkpoint(TRUNCATE); PRAGMA shrink_memory;` (tambahkan `?vacuum=1` untuk reklamasi penuh freelist), dan melaporkan `daemon_rss_mb` secara ringan tanpa lonjakan RAM:
  ```powershell
  Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance" `
    -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
  ```

---

## 3. Login Dashboard Lokal

1. Pastikan daemon sudah berjalan.
2. Buka `http://127.0.0.1:8768/` di browser.
3. Buka file `admin-token.txt` di folder proyek dan salin isinya.
4. Tempel token ke kolom login di dashboard lalu masuk.

Token ini melindungi seluruh endpoint admin lokal dan juga dipakai oleh ekstensi Chrome Cookie Sync.

---

## 4. Multi-Akun, Routing & Sinkronisasi Cookie (`extension/` v3.0.0)

Agar Gateway (`:8081`) dan Chat Agen Lokal dapat memanggil model Gemini Web (mendukung banyak akun Google sekaligus), sinkronkan cookie memakai ekstensi Chrome/Brave bawaan:

1. Buka `chrome://extensions` (atau `brave://extensions`).
2. Aktifkan **Developer mode** di pojok kanan atas.
3. Klik **Load unpacked** dan pilih folder `extension/` dari repositori ini.
4. Pastikan Anda sudah login ke `https://gemini.google.com/app` (atau slot `/u/1/`, `/u/2/`, dst.) di browser yang sama.
5. Klik ikon ekstensi **Gemini Omni Cookie Sync v3.0.0** di toolbar browser.
6. Tempel isi `admin-token.txt` ke kolom **Admin Token**, pilih akun target atau buat entri akun baru (label + slot `auth_user` otomatis terdeteksi).
7. Klik **1-Click Push to Gemini Omni** (atau gunakan **Export JSON Fallback** untuk menempel manual di tab **Akun & Routing**).

### Tab Akun & Routing serta Usage & Limit di Dashboard

- **Tab Akun & Routing (`#tab-accounts`):** Mengelola pool multi-akun Google (CRUD, prioritas, batas konkurensi per akun, soft-limit per jam/harian, *Clear Cooldown*, *Sync* per akun, *Verifikasi Semua Akun*) serta strategi routing (`priority_failover`, `round_robin`, atau `pinned` akun tertentu) melalui `/api/accounts*` dan `PUT /api/gateway/routing`.
- **Tab Usage & Limit (`#tab-usage`):** Memantau pemakaian per akun (`1h`, `24h`, `7d`, `30d`), progress bar kuota, countdown cooldown 429 secara live via SSE, tabel event request/error, serta ekspor laporan bebas kredensial (`GET /api/usage/export?format=json|csv`).
- **Sinkronisasi Model Per-Akun (Dinamis):** Daftar model di Dashboard (**Chat Agen Lokal**), `/v1/models`, dan `/v1beta/models` menggabungkan katalog model aktif tiap akun sehat di pool (Pro: `Auto`, `4 Hydrogen`, `4 Neon` dengan Thinking `Low`/`Medium`/`High`; Plus: `Auto` & `4 Hydrogen`; Free/Anonim: `Auto`; Ultra: termasuk `4 Carbon`).
- **Maintenance Jangka Panjang:** Katalog model + `gemini_bl` + `query_signature` disinkronkan otomatis saat daemon startup, saat 1-Click Push cookie, dan lewat **Session Health Watchdog** periodik (disimpan ke `omni.db`), dengan auto-discovery `ChatLayoutSurfaceBootstrapQuery` bila Google memutar hash GraphQL. Sync manual tetap tersedia lewat Dashboard atau CLI:
  ```powershell
  .\target\release\gemini-omni.exe models sync --data-dir .
  .\target\release\gemini-omni.exe doctor --json
  ```

---

## 5. Pengaturan Akses PC & Keamanan

Sebelum menjalankan agen atau menghubungkan MCP ke luar, atur batas akses PC di dashboard:

1. Buka tab **Log & Pengaturan** lalu masuk ke panel **Akses PC & Keamanan (Access Scope)**.
2. Pilih **Mode Akses PC**:
   - `full`: Akses ke semua folder aman dan kontrol PC.
   - `project`: Hanya folder yang tercantum di daftar **Folder Diizinkan**.
   - `app`: Hanya kontrol aplikasi/window yang ada di daftar **Aplikasi / Window Diizinkan**.
   - `combined`: Gabungan folder proyek yang diizinkan dan kontrol aplikasi yang diizinkan.
3. Atur **Persetujuan Tool Mutating** (otomatis atau minta persetujuan) dan **Timeout Approval (detik)**.
4. Centang opsi pembatasan GUI global jika perlu, lalu klik **Simpan Akses PC**.

Lapisan keamanan yang selalu aktif:
- Folder sistem OS (`C:\Windows`, `Program Files`, `AppData`) dan file rahasia (`.env`, `.ssh`, token/cookie) tetap dilindungi.
- Tool yang bersifat destruktif tetap berstatus `ask` dan masuk ke tab **Persetujuan & Undo** sebelum dieksekusi, disertai snapshot undo otomatis untuk perubahan file.

---

## 6. Plugin Desktop & Skill FTS5

### Mengelola Plugin Eksternal (REA, rust-anything, AGY/Claude)

Anda bisa mengelola plugin lewat CLI maupun tab **Plugin & Tool** di dashboard:

```powershell
# Lihat daftar plugin yang terdeteksi
.\target\release\gemini-omni.exe plugins list

# Aktifkan plugin yang diinginkan
.\target\release\gemini-omni.exe plugins enable rea
.\target\release\gemini-omni.exe plugins enable rust-anything

# Sinkronkan ulang plugin
.\target\release\gemini-omni.exe plugins sync
```

Khusus untuk plugin **REA** di tab **Plugin & Tool**, tersedia dua mode tombol cepat pada bagian **Kebijakan Tool**:
- **REA Ringkas (17 tool)**: Menampilkan 17 tool inti agar konteks klien MCP tetap ringkas dan cepat.
- **REA Penuh (263 tool)**: Membuka seluruh 263 tool REA jika dibutuhkan untuk tugas spesifik.

### Sinkronisasi & Pemakaian Skill (`SKILL.md`)

Indeks file `SKILL.md` dari `.agents`, `.gemini`, dan plugin terpasang ke database SQLite FTS5:

```powershell
.\target\release\gemini-omni.exe skills sync
```

Untuk memanggil skill di Chat Agen Lokal, ketik `/nama-skill` diikuti instruksi Anda, misalnya:

```text
/rust-anything Ringkas struktur proyek ini
```

---

## 7. Menghubungkan ke Google Gem / Gemini Web lewat Tunnel

Jika Anda ingin Google Gem (di `gemini.google.com`) memakai tool PC dan plugin dari `gemini-omni`:

1. Jalankan daemon dengan tunnel aktif (atau buka tunnel dari **Dashboard -> Buka Tunnel MCP**):
   - **Tailscale Funnel** (URL HTTPS permanen, port default `:8443`):
     ```powershell
     .\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443
     ```
   - **Cloudflare Quick Tunnel** (URL HTTPS sementara tanpa akun):
     ```powershell
     .\scripts\start.ps1 -Tunnel cloudflare
     ```
2. Salin **URL Endpoint MCP Aktif** dari dashboard (atau dari file `public-url.txt`), formatnya `https://<host-tunnel>/<secret-token>/mcp`.
3. Di **Google Gem / Gemini Web**, tambahkan koneksi MCP baru dengan URL tersebut.
4. Klik **Sync** di pengaturan koneksi MCP Gem untuk memuat daftar tool terbaru (ulangi **Sync** setiap kali Anda mengubah mode **REA Ringkas** / **REA Penuh** atau mengaktifkan plugin baru).
5. Saat Gem meminta izin memanggil tool, pilih **Always allow** agar panggilan tool berikutnya tidak terhenti oleh prompt berulang.

### Alur `browser_open` (CDP `127.0.0.1:9222`) ke REA Web Inspection

Saat agen memanggil `browser_open`, `gemini-omni` akan terhubung ke sesi Chrome/Brave lewat Chrome DevTools Protocol (CDP) pada port `127.0.0.1:9222` (atau meluncurkan instance browser dengan debugging port `9222` jika belum ada yang aktif). Setelah halaman terbuka di CDP `9222`, tool inspeksi web REA dapat langsung membaca DOM, memeriksa network/console, atau berinteraksi dengan tab yang sama.

---

## 8. Chat Agen Otonom Lokal & API Gateway

### Chat Agen Otonom Lokal (Tanpa Tunnel)

1. Buka dashboard `http://127.0.0.1:8768/` dan pilih tab **Chat Agen Lokal**.
2. Pilih model (`Auto`, `4 Hydrogen`, `4 Neon`, atau `4 Carbon`) dan tingkat thinking (`Low`, `Medium`, `High`).
3. Ketik perintah biasa atau awali dengan `/nama-skill`. Agen akan mengeksekusi loop multi-langkah langsung di PC menggunakan tool lokal, plugin MCP aktif, dan konteks dari `memory.md` / `AGENT_RULES.md`.

### Contoh API Gateway (`:8081`)

Mulai `v0.6.1`, Gateway `:8081` bersifat **fail-closed** secara default: jika `gateway.api_keys` kosong, gunakan token dari `secret-token.txt` (atau set `gateway.allow_unauthenticated_localhost = true` di `config.json` untuk opt-in lokal tanpa token).

**`curl` (Chat Completions):**

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Halo"}]}'
```

**OpenAI Python SDK:**

```python
from pathlib import Path
from openai import OpenAI

api_key = Path("secret-token.txt").read_text().strip()
client = OpenAI(base_url="http://127.0.0.1:8081/v1", api_key=api_key)
resp = client.chat.completions.create(
    model="gemini-4-neon@think=medium",
    messages=[{"role": "user", "content": "Ringkas isi folder saat ini."}],
)
print(resp.choices[0].message.content)
```

**Endpoint Gaya Gemini CLI (`/v1beta/models`):**

Arahkan base URL klien ke `http://127.0.0.1:8081` dengan model seperti `gemini-4-hydrogen`, `gemini-4-neon`, atau `gemini-4-carbon` pada path `/v1beta/models/{model}:generateContent`.

---

## 9. Troubleshooting Singkat

- **Cookie gagal atau Gateway mengembalikan error autentikasi:**
  Buka `chrome://extensions`, klik tombol **Reload** pada ekstensi **Gemini Omni Cookie Sync v3.0.0**, pastikan tab `gemini.google.com` masih login, lalu klik **1-Click Push to Gemini Omni** lagi.
- **Lampiran gambar di Gateway ditolak (400 Bad Request):**
  Gateway membatasi maksimal **6 gambar per request** pada `/v1/chat/completions` dan `/v1beta/models/{model}:generateContent` untuk menjaga kestabilan memori. Kurangi jumlah lampiran gambar atau pecah menjadi beberapa request.
- **Tool baru atau perubahan REA Ringkas/Penuh belum muncul di Google Gem:**
  Buka pengaturan MCP di Google Gem lalu klik **Sync** ulang agar skema tool terbaru terbaca.
- **`browser_open` atau inspeksi web REA gagal terhubung ke browser:**
  Pastikan port `127.0.0.1:9222` tidak diblokir dan tutup jendela Chrome/Brave debugging yang macet jika perlu, atau jalankan Chrome dengan flag `--remote-debugging-port=9222` sebelum memanggil `browser_open`.
