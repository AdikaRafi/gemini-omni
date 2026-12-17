<p align="center">
  <img src="assets/readme/hero.svg" alt="Gemini Omni: Daemon Rust Terpadu untuk LLM Gateway, Server MCP PC, dan Admin SPA" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="Status CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="Lisensi MIT"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange?style=flat-square" alt="Rust Edition 2024">
  <img src="https://img.shields.io/badge/version-0.6.1-brightgreen?style=flat-square" alt="Versi 0.6.1">
  <img src="https://img.shields.io/badge/platform-windows--first-0078D4?style=flat-square" alt="Windows-first">
</p>

<p align="center">
  <a href="README.md">English</a> |
  <strong>Bahasa Indonesia</strong> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.es.md">Español</a>
</p>

**Gemini Omni** adalah satu daemon Rust hemat RAM (`~17 MB` idle RSS) yang menggabungkan Gemini Web2API Gateway multi-akun (`:8081`), Server MCP PC terproteksi (`:8767`) dengan tunnel Tailscale/Cloudflare, Admin SPA offline-first (`:8768`), serta pencarian `SKILL.md` berbasis SQLite FTS5.

> **Catatan Platform & Ketentuan:** Gemini Omni bersifat **Windows-first** (`win32job`, `uiautomation`, skrip lifecycle PowerShell). Gateway Web2API memakai cookie sesi browser; gunakan secara bijak dan risiko terkait Terms of Service upstream ditanggung pengguna.

## Pratinjau Dashboard

<p align="center">
  <img src="assets/readme/dashboard.png" alt="Dashboard Admin SPA lokal Gemini Omni (data demo tersanitasi)" width="100%">
</p>

<sub>Dirender offline menggunakan telemetri demo tersanitasi pada mode gelap — kartu pool multi-akun, grafik trafik 24 jam, KPI RAM/CPU/skill langsung, dan status tunnel.</sub>

## Sorotan Utama

- **68 tool PC lokal bawaan** dalam 14 kategori (`System`, `File`, `Shell`, `Screen`, `Window`, `Mouse`, `Keyboard`, `GUI / UIA`, `Productivity`, `Browser`, `Git`, `Obsidian`, `Context`, dan `Skills`).
- **Pool multi-akun & failover** dengan label tier, routing prioritas, pemulihan cooldown 429/401, soft limit per jam/hari, serta sinkronisasi cookie browser 1-klik.
- **Hub plugin MCP eksternal** dengan penemuan `SKILL.md` progresif berbasis SQLite FTS5 (`porter unicode61` + `trigram`).
- **Postur keamanan fail-closed** secara bawaan di `v0.6.1`: token TTL HMAC ber-scope (`omni1.*`), ekstraksi `X-Forwarded-For` paling kanan, proteksi direktori OS/file rahasia, antrean approval, snapshot undo, dan sensor `SecretScrubber` langsung.

## Mulai Cepat

Membutuhkan toolchain Rust (`cargo`) di Windows.

```powershell
# 1. Build binary release
cargo build --release

# 2. Jalankan daemon di latar belakang (lokal saja)
.\scripts\start.ps1

# Atau ekspos MCP ke publik lewat Tailscale Funnel (:8443)
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Cek status, pemakaian RAM, dan diagnostik
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json
```

Buka `http://127.0.0.1:8768/` lalu masuk menggunakan token di `admin-token.txt` (dibuat otomatis saat dijalankan pertama kali).

## Layanan & Port

| Layanan | Alamat | Fungsi |
| :--- | :--- | :--- |
| **LLM Gateway** | `http://127.0.0.1:8081` | Endpoint kompatibel OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`), dan Google (`/v1beta/models`) dengan pool multi-akun, failover 429/401, dan hingga 6 lampiran gambar per request. |
| **Server MCP PC** | `http://127.0.0.1:8767` | Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`), dan `/health` minimal untuk tool PC lokal serta plugin MCP eksternal. |
| **Admin SPA & Agen** | `http://127.0.0.1:8768` | Dashboard khusus localhost untuk routing akun, batas pemakaian, plugin, skill, cakupan akses, approval, snapshot undo, dan chat agen lokal. |

## Arsitektur

<p align="center">
  <img src="assets/readme/architecture.svg" alt="Arsitektur Workspace 7 Crate Gemini Omni" width="100%">
</p>

Workspace terbagi dalam 7 crate: `omni-core`, `omni-egress`, `omni-gemini`, `omni-proc`, `omni-server`, `omni-skills`, dan `omni-tools`.

## Perintah CLI

| Perintah | Ringkasan |
| :--- | :--- |
| `serve` | Menjalankan daemon terpadu Gateway (`:8081`), MCP (`:8767`), dan Admin (`:8768`) |
| `doctor` / `status` | Memeriksa kesiapan runtime, SQLite FTS5, root skill lokal, dan versi daemon |
| `skills` / `plugins` | Mencari skill agen terindeks dan mengelola plugin MCP eksternal |
| `models` | Memeriksa atau menyinkronkan model Gemini Web dinamis per akun |
| `tunnel` | Memeriksa atau menghentikan tunnel MCP Tailscale / Cloudflare |
| `mcp-token` | Membuat token TTL HMAC stateless jangka pendek (`omni1.*`) untuk akses MCP |
| `cdp-login` | Membuka jendela login Chromium sekali pakai untuk menyimpan cookie lewat CDP |
| `connect` | Membuat, menulis, atau menghapus konfigurasi client (`claude`, `opencode`, `codex`, `cursor`) |
| `launch` / `relay` | Menjalankan sesi Claude Code / Antigravity terisolasi atau memasang agen relay berbasis tier |

## Contoh API Gateway (`:8081`)

Mulai `v0.6.1`, `:8081` bersifat **fail-closed secara bawaan**: bila `gateway.api_keys` kosong, client wajib mengirim token dari `secret-token.txt` (atau mengaktifkan `gateway.allow_unauthenticated_localhost = true` secara eksplisit di `config.json`).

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

Untuk client gaya Gemini, arahkan base URL ke `http://127.0.0.1:8081` lalu panggil `/v1beta/models/{model}:generateContent` dengan header `x-goog-api-key`.

</details>

## Sinkronisasi Cookie Multi-Akun (`extension/`)

1. Buka `chrome://extensions` (atau `brave://extensions`) lalu aktifkan **Developer mode**.
2. Klik **Load unpacked** dan pilih folder `extension/`.
3. Login ke `https://gemini.google.com/app`, buka **Gemini Omni Cookie Sync**, tempel `admin-token.txt`, lalu klik **1-Click Push to Gemini Omni**.

## Keamanan & Maintenance

- **Zero-Trust MCP:** Token TTL HMAC-SHA256 ber-scope (`omni1.*`, `readonly` atau `full`, opsional ikat IP), ekstraksi `X-Forwarded-For` paling kanan pada proxy loopback, CORS Host/Origin ketat, dan `Fail2BanStore`.
- **Autentikasi Fail-Closed & Rotasi Atomik:** TOTP Admin menolak login (`503`) bila aktif dengan secret kosong/hilang; rotasi darurat menulis ulang token secara atomik dan menyegarkan `SecretScrubber` langsung.
- **Proteksi Eksekusi:** Direktori sistem OS dan file rahasia diblokir; tool destruktif wajib approval dan membuat snapshot undo; `SecretScrubber` menyensor token di log maupun output tool.
- **Kebersihan Storage:** SQLite berjalan dalam mode WAL dengan `PRAGMA auto_vacuum = INCREMENTAL`. Jalankan kompaksi dan pemulihan freelist penuh kapan saja:

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

## Lisensi

Berlisensi di bawah [Lisensi MIT](LICENSE).
