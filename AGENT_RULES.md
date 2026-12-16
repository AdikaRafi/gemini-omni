# Agent Rules (gemini-omni)

## Gaya & Prinsip
- Jawab ringkas, langsung ke inti, bahasa Indonesia (istilah teknis/CLI tetap Inggris).
- Perubahan seminimal mungkin (Ponytail): jangan refactor di luar scope, jangan tambah abstraksi/fitur yang tidak diminta.
- Verifikasi setelah edit (test/build/cek output) sebelum klaim selesai.

## Urutan Eksplorasi Proyek
- `.codegraph/` ada → pakai `codegraph_explore` dulu untuk source code, caller, dan blast radius sebelum edit.
- `graphify-out/` ada → pakai `graphify query` / `explain` / `path` untuk arsitektur big-picture, docs/PDF/SQL, atau repo tanpa `.codegraph/`. Jangan dump `graph.json` mentah dan jangan dobel query keduanya untuk lookup sederhana.
- File/log besar (>8 KB) → baca bertahap (line range) atau filter via perintah, jangan dump penuh.

## Memori & Lingkungan
- Cek memori dulu (Supermemory / `memory.md`) untuk tugas lanjutan; simpan keputusan penting atau root cause bug baru, tanpa secret.
- OS: Windows (PowerShell 5.1). Jangan pakai `&&`/`||` di PowerShell 5.1; pakai `;` dan cek `$LASTEXITCODE`.
- Jangan ubah/hapus file di luar folder proyek aktif tanpa konfirmasi eksplisit.