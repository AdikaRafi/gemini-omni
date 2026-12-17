<p align="center">
  <img src="assets/readme/hero.svg" alt="Gemini Omni: Daemon Rust Terpadu untuk LLM Gateway, Server MCP PC, dan Admin SPA" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AdikaRafi/gemini-omni/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/AdikaRafi/gemini-omni/ci.yml?branch=main&style=flat-square&label=CI" alt="Status CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="Lisensi MIT"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange?style=flat-square" alt="Rust Edition 2024">
  <img src="https://img.shields.io/badge/version-0.6.1-brightgreen?style=flat-square" alt="Versi 0.6.1">
</p>

<p align="center">
  <a href="README.md">English</a> |
  <strong>Bahasa Indonesia</strong> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.es.md">Español</a>
</p>

**Gemini Omni** adalah daemon Rust tunggal berjejak RAM rendah (`~17 MB` idle RSS) yang menggabungkan Gateway Gemini Web2API (`:8081`), Server MCP PC terhardening (`:8767`) dengan tunnel Tailscale/Cloudflare, Dashboard Admin SPA lokal (`:8768`), dan indeks skill `SKILL.md` berbasis SQLite FTS5.

> **Catatan Platform & ToS:** Gemini Omni dibangun **Windows-first** (`win32job`, `uiautomation`, skrip PowerShell). Gateway Web2API memakai cookie sesi browser; gunakan secara bijak dengan risiko ToS ditanggung pengguna.

## Mulai Cepat

Pastikan Rust toolchain (`cargo`) terpasang di Windows:

```powershell
# 1. Build binary release
cargo build --release

# 2. Jalankan daemon (lokal saja)
.\scripts\start.ps1

# Atau ekspos MCP via Tailscale Funnel (:8443)
.\scripts\start.ps1 -Tunnel tailscale -Expose public -HttpsPort 8443

# 3. Cek status, pemakaian RAM, dan diagnostik
.\scripts\start.ps1 -Status
.\target\release\gemini-omni.exe doctor --json
```

Buka dashboard lokal di `http://127.0.0.1:8768/` dan masuk memakai token di `admin-token.txt`.

## Layanan & Port

| Layanan | Alamat | Fungsi |
| :--- | :--- | :--- |
| **LLM Gateway** | `http://127.0.0.1:8081` | Endpoint kompatibel OpenAI (`/v1/chat/completions`, `/v1/models`, `/v1/responses`), Anthropic (`/v1/messages`), dan Google (`/v1beta/models`) dengan pool multi-akun, failover 429/401, dan maks. 6 gambar/request. |
| **PC MCP Server** | `http://127.0.0.1:8767` | Streamable HTTP (`/{token}/mcp`), SSE (`/{token}/sse`), dan `/health` ringkas untuk tool PC dan plugin eksternal. |
| **Admin SPA & Agen** | `http://127.0.0.1:8768` | Dashboard web localhost untuk routing akun, limit usage, plugin, skill, access scope, approval, snapshot undo, dan Chat Agen Lokal. |

## Arsitektur

<p align="center">
  <img src="assets/readme/architecture.svg" alt="Arsitektur Workspace 7-Crate Gemini Omni" width="100%">
</p>

## Contoh API Gateway (`:8081`)

Mulai `v0.6.1`, `:8081` bersifat **fail-closed** secara default: jika `gateway.api_keys` kosong, klien wajib mengirim token dari `secret-token.txt` (atau aktifkan `gateway.allow_unauthenticated_localhost = true` di `config.json`).

```bash
curl http://127.0.0.1:8081/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $(cat secret-token.txt)" \
  -d '{"model":"gemini-4-neon@think=high","messages":[{"role":"user","content":"Halo"}]}'
```

## Sinkronisasi Cookie Multi-Akun (`extension/`)

1. Buka `chrome://extensions` (atau `brave://extensions`) dan aktifkan **Developer mode**.
2. Klik **Load unpacked** lalu pilih folder `extension/`.
3. Login ke `https://gemini.google.com/app`, buka ekstensi **Gemini Omni Cookie Sync**, tempel `admin-token.txt`, dan klik **1-Click Push to Gemini Omni**.

## Keamanan & Maintenance

- **Zero-Trust MCP:** Token TTL HMAC-SHA256 (`omni1.*`, `readonly`/`full`, opsional ikat IP), ekstraksi `X-Forwarded-For` paling kanan, CORS ketat, dan `Fail2BanStore`.
- **Proteksi Eksekusi:** Folder sistem OS & file rahasia dilindungi; tool destruktif butuh approval dan membuat snapshot undo; `SecretScrubber` menyensor token di log.
- **Kebersihan Storage:** SQLite memakai WAL + `PRAGMA auto_vacuum = INCREMENTAL`. Jalankan maintenance dan vacuum penuh kapan saja:

```powershell
Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:8768/api/control/maintenance?vacuum=1" `
  -Headers @{ "x-admin-token" = (Get-Content .\admin-token.txt -Raw).Trim() }
```

## Lisensi

Dirilis di bawah [Lisensi MIT](LICENSE).
