# gemini-omni

`gemini-omni` unifies `gemini-web2api` and `gemini-pc-agent` into a single low-RAM static Rust binary daemon powered by Tokio, Axum, and SQLite WAL+FTS5, with native Antigravity (`SKILL.md` / `agentskills.io`) progressive skill discovery.

## Architecture (7 Crates)

- `omni-core`: Config v3, 3-layer path containment, secret scrubbing, rate limiter, TOTP, undo, SQLite WAL+FTS5 (`porter unicode61` + `trigram`).
- `omni-egress`: Async DNS-pinning `EgressProxy` and URL/CIDR SSRF policy protecting browser tools and gateway image fetches.
- `omni-skills`: AGY / Open Agent Skills indexer, 3-tier progressive loader, workspace rules (`GEMINI.md` / `AGENTS.md`), lifecycle hooks, dynamic `tool_search`, and `ctx_query` output compaction.
- `omni-gemini`: Gemini Web `StreamGenerate` RPC, auto-refresh `SNlM0e` / `cfb2h`, multi-cookie pool, Scotty upload, streaming tool parser, and fallback `LlmProvider` adapters.
- `omni-proc`: Unified async `ProcessSupervisor` (Win32 `CREATE_SUSPENDED` Job Objects / POSIX `killpg`) and workflow scheduler.
- `omni-tools`: 62 PC tools (FS, Git, Obsidian, Context, System, native COM UIA, GDI/DXGI screen capture, input, direct CDP browser) plus pooled external MCP hub.
- `omni-server`: Single binary hosting `:8081` (LLM Gateway), `:8767` (MCP Server), `:8768` (Local Admin SPA via `rust-embed`), local autonomous agent loop, optional Telegram bridge, and optional Windows tray.

## Inputs

- CLI subcommands: `doctor [--json]`, `status [--json]`, `--version`.
- Configuration and runtime state in `config.json` and SQLite database (`omni.db`).
- Read-only AGY skill roots (`~/.agents/skills`, `~/.gemini/config/skills`, `.agents/skills`).
- Reference baselines exported in `spec/obligations/gemini-web2api.json` and `spec/obligations/gemini-pc-agent.json`.

## Outputs

- `status`: concise readiness summary (plain text or deterministic JSON).
- `doctor`: OS/arch, SQLite version, FTS5 porter+trigram verification, compiled feature flags, and discovered skill root counts.
- Exit code `0` on success, non-zero on invalid CLI arguments or database failure.

## Errors

- Invalid CLI subcommands or flags print usage to `stderr` and exit with code `2`.
- Database initialization or FTS5 verification errors print to `stderr` and exit with code `1`.

## Out of scope

- No Electron/Tauri WebView shell; the Admin UI is an offline-first embedded SPA served over localhost HTTP.
- No bundled neural embedding / ONNX runtime in the default build; discovery uses SQLite FTS5 BM25 + trigram to stay under 35 MB idle RSS.
- Reference directories `e:\Test\gemini-web2api-main` and `e:\Test\gemini-pc-agent-main` are read-only oracles and are never modified.

## Open questions

- [x] Target directory and binary name: `e:\Test\gemini-omni` (`gemini-omni`).
- [x] Browser automation engine: direct Rust CDP (`chromiumoxide` feature flag) routed through `omni-egress`.
- [x] Default AGY skill mounts: read-only discovery from `~/.agents/skills`, `~/.gemini/config/skills`, and workspace `.agents/skills`.
