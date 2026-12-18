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

**Gemini Omni** dikompilasi menjadi satu daemon Rust yang menjalankan gateway Gemini Web2API multi-akun (`:8081`), server MCP PC lokal (`:8767`) dengan opsi tunnel Tailscale atau Cloudflare, Admin SPA yang disematkan di binary via `rust-embed` (`:8768`), serta pencarian `SKILL.md` berbasis SQLite FTS5.

> **Pemberitahuan Platform & Ketentuan:** Gemini Omni mengutamakan **Windows** (`win32job`, `uiautomation`, skrip siklus hidup PowerShell). Gateway Web2API mengirim permintaan memakai cookie sesi browser; gunakan secara bertanggung jawab dan pahami risiko terhadap Ketentuan Layanan penyedia upstream.

## Pratinjau Dashboard

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Dashboard Admin SPA lokal Gemini Omni (data demo tersanitasi)" width="100%">
</p>

<sub>Tangkapan layar statis memakai telemetri demo tersanitasi dalam mode gelap: kartu pool multi-akun, grafik trafik 24 jam, KPI RAM/CPU/skill, dan status tunnel.</sub>

## Kemampuan Utama

- **68 tool PC lokal bawaan** dalam 14 kategori (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context`, dan `Skills`).
- **Pooling multi-akun dan failover** dengan label tier, routing prioritas, pemulihan cooldown 429/401, batas lunak per jam/hari, dan sinkronisasi cookie lewat ekstensi browser.
- **Hub plugin MCP eksternal** dengan penemuan bertahap `SKILL.md` berbasis SQLite FTS5 (`porter unicode61` dan `trigram`).
- **Default fail-closed di `v0.6.1`:** token HMAC TTL berskope (`omni1.*`), pembacaan hop `X-Forwarded-For` paling kanan pada proxy loopback, pemblokiran path OS/rahasia, antrean persetujuan, snapshot undo, dan redaksi `SecretScrubber`.

## Mulai Cepat

Memerlukan toolchain Rust (`cargo`) di Windows.

```powershell
# 1. Build binary release
cargo build --release

# 2. Jalankan daemon di latar belakang (lokal saja)
.\scripts\start.ps1

# Atau ekspos MCP ke publik lewat Tailscale Funnel (:8443)
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Cek status, RSS proses, dan diagnostik
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json

# 4. Hentikan daemon
.\scripts\start.ps1 -Stop
```

Secara default, `.\scripts\start.ps1` memakai root repositori sebagai direktori data (ubah dengan `-DataDir`). Buka `http://127.0.0.1:8768/` lalu masuk menggunakan token di `admin-token.txt` (dibuat otomatis saat dijalankan pertama kali di direktori data bersama `secret-token.txt`).

## Layanan & Port

| Ikon | Layanan | Alamat | Fungsi |
| :---: | :--- | :--- | :--- |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo umum Gemini Omni"> | **LLM Gateway** | `http://127.0.0.1:8081` | Endpoint OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`, `/v1/messages/count_tokens`), Google (`/v1beta/models`), dan `/v1/agent/run` dengan pooling multi-akun, failover 429/401, dan maksimal 6 lampiran gambar per permintaan. |
| <img src="assets/brand/mcp-logo.svg" width="28" height="28" alt="Logo server MCP Gemini Omni"> | **Server MCP PC** | `http://127.0.0.1:8767` | Streamable HTTP (`/mcp`, `/{token}/mcp`), SSE (`/sse`, `/{token}/sse`), metadata ikon (`/logo.png`), dan `/health` minimal tanpa autentikasi untuk tool PC lokal serta plugin MCP eksternal. |
| <img src="assets/brand/logo.svg" width="28" height="28" alt="Logo Admin SPA Gemini Omni"> | **Admin SPA & Agen** | `http://127.0.0.1:8768` | Dashboard khusus localhost (aset dibundel ke binary via `rust-embed`) untuk routing, batas pemakaian, plugin, skill, cakupan akses, persetujuan, snapshot undo, dan chat agen lokal. |
| <img src="assets/brand/extension-logo.svg" width="28" height="28" alt="Logo ekstensi Cookie Sync Gemini Omni"> | **Ekstensi Cookie Sync** | `extension/` (MV3) | Ekstensi Chromium (`v3.0.0`) untuk menyinkronkan cookie sesi Google multi-akun, token XSRF, dan tier model Gemini langsung ke `127.0.0.1:8768`. |

## Arsitektur

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/readme/architecture-light.svg">
    <img src="assets/readme/architecture-light.svg" alt="Arsitektur Workspace 7 Crate Gemini Omni" width="100%">
  </picture>
</p>

Workspace ini terdiri dari 7 crate: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills`, dan `omni-tools`.

## Perintah CLI

| Perintah | Ringkasan |
| :--- | :--- |
| `serve` | Menjalankan Gateway (`:8081`), MCP (`:8767`), dan Admin (`:8768`) dalam satu daemon |
| `doctor` | Memeriksa kesiapan runtime, SQLite FTS5, dan root skill AGY lokal (`--json`, `--live-probe`) |
| `status` | Menampilkan kesiapan dan versi daemon (`--json`) |
| `skills` | Menyinkronkan dan mencari AGY / Open Agent Skills di indeks SQLite FTS5 |
| `plugins` | Mendeteksi, mengaktifkan, menonaktifkan, dan menyinkronkan plugin eksternal (REA, rust-anything, AGY, Claude) |
| `models` | Memeriksa atau menyinkronkan model Gemini Web per akun ke `omni.db` |
| `tunnel` | Memeriksa atau menghentikan tunnel MCP Tailscale atau Cloudflare |
| `mcp-token` | Membuat token HMAC TTL stateless (`omni1.*`, `full` atau `readonly`, opsional `--ip`) |
| `cdp-login` | Membuka jendela login Chromium terisolasi via CDP (`--account <id>`) |
| `connect` | Membuat, menulis, atau menghapus konfigurasi klien (`claude`, `opencode`, `codex`, `cursor`, atau `all`) |
| `launch` | Menjalankan `claude` atau `agy` di env Gemini Omni terisolasi tanpa mengubah pengaturan global (`--dry-run` tersedia) |
| `relay` | Memasang file relay subagent sadar-tier untuk `antigravity` atau `claude` |

## Penggunaan API Gateway (`:8081`)

Mulai `v0.6.1`, `:8081` bersifat **fail-closed secara default**: saat `gateway.api_keys` kosong, `gateway.allow_unauthenticated_localhost` tetap `false`, sehingga klien wajib mengirim token dari `secret-token.txt` (atau mengubah `gateway.allow_unauthenticated_localhost = true` secara eksplisit di `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Halo"}]}'
```

<details>
<summary>Contoh OpenAI Python SDK &amp; Google Gemini CLI</summary>

```python
from pathlib import Path
from openai import OpenAI

api_key = Path("secret-token.txt").read_text().strip()
client = OpenAI(base_url="http://127.0.0.1:8081/v1", api_key=api_key)
resp = client.chat.completions.create(
    model="gemini-4-neon@think=medium",
    messages=[{"role": "user", "content": "Ringkas isi workspace saat ini."}],
)
print(resp.choices[0].message.content)
```

Untuk klien bergaya Gemini, arahkan base URL ke `http://127.0.0.1:8081` lalu panggil `/v1beta/models/{model}:generateContent` dengan header `x-goog-api-key`.

</details>

## Multi-Akun & Sinkronisasi Cookie (`extension/`)

1. Buka `chrome://extensions` (atau `brave://extensions`) lalu aktifkan **Developer mode**.
2. Klik **Load unpacked** dan pilih folder `extension/`.
3. Masuk ke `https://gemini.google.com/app`, buka popup **Gemini Omni Sync**, tempel token dari `admin-token.txt`, lalu klik **Sync to Gemini Omni**.

## Keamanan & Pemeliharaan

- **Kontrol akses MCP:** Token TTL HMAC-SHA256 berskope (`omni1.*`, `readonly` atau `full`, opsional pengikatan IP), pembacaan hop `X-Forwarded-For` valid paling kanan hanya saat peer TCP langsung berupa loopback (`127.0.0.1` atau `::1`), validasi `Origin` CORS ketat, dan `Fail2BanStore`.
- **Autentikasi fail-closed dan rotasi atomik:** Admin TOTP menolak login dengan HTTP `503` jika diaktifkan saat `admin-totp.txt` tidak ada atau kosong. Rotasi darurat menulis ulang token secara atomik dan menyegarkan `SecretScrubber`.
- **Kontrol path dan tool:** Direktori OS terlindungi dan file rahasia (`secret-token.txt`, `admin-token.txt`, `admin-totp.txt`) diblokir. Tool destruktif memerlukan persetujuan dan mencatat snapshot undo, sementara `SecretScrubber` menyamarkan token di log dan output tool.
- **Pemeliharaan SQLite:** `omni.db` berjalan dalam mode WAL dengan `PRAGMA auto_vacuum = INCREMENTAL`. Jalankan pemadatan dan reklamasi penuh freelist sesuai kebutuhan:

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

<details>
<summary>Aset Brand &amp; Identitas Visual (<code>assets/brand/</code>)</summary>

Seluruh ikon dan banner mengikuti sistem desain repositori ([`design.md`](design.md) dan [`assets/brand/DESIGN_PHILOSOPHY.md`](assets/brand/DESIGN_PHILOSOPHY.md)): Obsidian (`#13161D`), Warm Paper (`#F4F5F7`), Terracotta (`#C2410C` / `#EA580C`), Teal (`#0F766E` / `#14B8A6`), dan Amber (`#B45309` / `#F59E0B`).

| Aset | Sumber &amp; Ekspor | Target Sinkronisasi |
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
