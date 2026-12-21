# Gemini Omni Local Control Plane - Design System Specification (`design.md`)

> Synthesized from the 3 user visual references (Finnova, Finexy, Intelly) and filtered through `antislop`, `antislop-ui`, `antislop-pixel`, and `taste-skill` (`during` mode).

## 1. Identity & Direction
- **Product Kind:** `software` (Local AI Gateway, Multi-Account Pool & MCP Control Plane).
- **Character:** Editorial clarity meets operational precision. Warm light canvas with crisp solid cards, high-contrast charcoal ink, one decisive accent per screen, and a dark split-inspector panel for master-detail triage.
- **Anti-Slop Locks:**
  - Zero em dashes (`—`) anywhere in UI copy; use commas, colons, periods, or parentheses.
  - Zero invented statistics, dummy user rows, or fake percentages (R-17). Every metric binds directly to live `/api/*` endpoints or renders an honest empty state.
  - Zero decorative emojis, zero glow-everywhere, zero glassmorphism stacking, zero dead links or non-functional buttons (R-24, R-26).
  - Existing brand asset `web/logo.png` retained; per-account visual identity uses deterministic 2-letter initial avatars (`PU`, `BC`, etc.) with high-contrast color coding (R-23).

## 2. Color Palette & Contrast (WCAG AA Verified)
Capped at **3 core colors + 1 primary accent** (R-29), plus semantic state colors only where state exists (R-31).

### Light Mode (Default)
| Token | Value | Role & Contrast Justification |
| :--- | :--- | :--- |
| `--bg` | `#F4F5F7` | Warm neutral app canvas (reduces glare vs stark `#FFFFFF`). |
| `--surface` | `#FFFFFF` | Solid card and topbar background. |
| `--subtle` | `#ECEEF2` | Secondary surface, input well, table header, inactive chips. |
| `--ink` | `#12141A` | Primary text (16.9:1 on `#FFFFFF`). |
| `--ink-muted` | `#4B5262` | Secondary labels & metadata (7.5:1 on `#FFFFFF`, passes AA). |
| `--border` | `#E1E4EA` | Crisp 1px structural hairline. |
| `--accent` | `#EA580C` | Warm terracotta/coral highlight accent (inspired by Finexy featured KPI card; white text contrast 4.6:1 on `#C2410C` / dark ink on soft tint). Note: primary solid buttons use `#C2410C` or `#12141A` charcoal for >5.1:1 AA compliance with `#FFFFFF`. |
| `--accent-solid` | `#C2410C` | Primary CTA & featured KPI solid surface (5.2:1 with `#FFFFFF`). |
| `--accent-soft` | `#FFF3ED` | Soft highlight tint for active pills/chips (dark ink `#9A3412` = 7.3:1). |
| `--rail-bg` | `#15171F` | Dark obsidian split-panel & top nav pill container (inspired by Finnova & Intelly). |
| `--rail-ink` | `#F4F6FA` | Text on dark obsidian surfaces (16.5:1). |
| `--rail-muted` | `#A0A7B8` | Secondary text on obsidian (7.2:1). |
| `--ok` | `#0F766E` | Active/healthy state (5.4:1 with `#FFFFFF`). |
| `--warn` | `#B45309` | Cooldown / approaching soft-limit (5.0:1 with `#FFFFFF`). |
| `--err` | `#BE123C` | Auth error / 429 / destructive action (6.1:1 with `#FFFFFF`). |

### Dark Mode (`body.dark`)
| Token | Value | Role |
| :--- | :--- | :--- |
| `--bg` | `#0E1015` | Deep neutral charcoal canvas. |
| `--surface` | `#171A22` | Elevated card surface. |
| `--subtle` | `#20242F` | Input wells and nested containers. |
| `--ink` | `#F1F3F8` | Primary text (15.8:1 on `#171A22`). |
| `--ink-muted` | `#A4ACB9` | Muted copy (7.6:1 on `#171A22`). |
| `--border` | `#2A303E` | Structural border. |
| `--accent-solid` | `#EA580C` | Primary CTA (`#12141A` or `#FFFFFF` verified >=4.6:1; use `#DC4C08` / `#F97316` with dark text `#111318` = 7.8:1). |

## 3. Typography & Spacing Scale
- **Font Family:** `'Plus Jakarta Sans', 'Segoe UI', system-ui, -apple-system, sans-serif` (geometric humanist clarity matching Finexy/Finnova without defaulting to raw monospace headings); `'JetBrains Mono', 'Cascadia Mono', Consolas, monospace` strictly for JSON, tokens, curl snippets, and numeric tabular columns (`font-variant-numeric: tabular-nums`).
- **Type Scale:**
  - Page Title (`h1`/`h2`): `1.5rem` (24px), weight `700`, letter-spacing `-0.025em`.
  - Section Card Title (`h3`): `1rem` (16px), weight `600`, letter-spacing `-0.01em`.
  - KPI Hero Number: `1.85rem` (29.6px), weight `700`, `tabular-nums`.
  - Body / Table: `0.875rem` (14px), line-height `1.5`.
  - Quiet Labels / Badges: `0.75rem` (12px), weight `600`.
- **Radius Scale (Deliberate, R-11):**
  - Cards & Master-Detail Container: `18px`
  - Nested Tiles / Inner Account Cards: `12px`
  - Inputs & Standard Buttons: `10px`
  - Top Navigation Pill Track & Primary Action Pills: `999px` (reserved strictly for the top pill bar, status pills, and primary CTA pill).
- **Elevation (R-12):**
  - Default cards sit flat with `1px solid var(--border)`.
  - Shadow reserved strictly for floating dropdowns, active modal dialog, toast stack, and hover lift (`translateY(-2px)`).

## 4. Shell & Structural Layout
1. **Top Navigation Bar:**
   - Left: Brand mark (`web/logo.png` 30x30) + `Gemini Omni` + version badge.
   - Center (Desktop): Obsidian pill switcher (`#15171F`) for core destinations (`Dasbor`, `Akun`, `Usage`, `Skill`, `Plugin`, `Gateway`) with solid white/accent active pill.
   - Right: Global Quick Jump / Search trigger, Theme Toggle (Sun/Moon), Language Toggle (`ID`/`EN`), and **Account Switcher Dropdown** (shows active routing mode or pinned account initials + quick switch to add/manage accounts).
2. **Collapsible Left Icon Rail (Desktop) + Slide-Over Drawer (Mobile <= 960px):**
   - Grouped destinations (focused Control Plane without local agent chat):
     - *Utama:* Dasbor, Akun & Routing, Usage & Limit, Panduan Pemakaian
     - *Kontrol MCP & Skill:* Skill (FTS5 + manual guide), Plugin & Tool (MCP hub + manual guide)
     - *Sistem & Keamanan:* Gateway & Connect (Gemini Add MCP, Claude Code, OpenCode, Codex, Cursor), Persetujuan & Undo, Ruang Kerja, Log & Pengaturan
   - Collapse button with `aria-expanded`, persistent `aria-label` on icon-only buttons, and `44px` minimum touch targets on mobile (R-03, R-39).
3. **Asymmetric Dashboard Overview (`#tab-dashboard`):**
   - **Row 1 (3-Column Asymmetric Grid):**
     - Left (1.35fr): **Gateway & Active Accounts Wallet Card** (active account count, routing strategy selector, compact horizontal strip of account mini-cards with initial avatars, tier badge, status dot for real live state only, and `+ Tambah Akun` button).
     - Middle (1fr): **2x2 Compact Operational KPI Grid** with 1 highlighted terracotta card (`Requests 24j`) and 3 crisp neutral cards (`RAM Sistem`, `CPU`, `Cooldown / 429`).
     - Right (1.15fr): **Requests Per Hour (24h) Mini Bar Chart** (SVG/CSS bar chart answering the explicit question: *"Trafik & Rate-Limit per Jam, 24 Jam Terakhir"*).
   - **Row 2 (Master-Detail Obsidian Split Panel, Finnova pattern):**
     - Left list: Active Tunnel & Background Jobs / Recent Account Health status rows.
     - Right detail pane: Live Tunnel Control (Tailscale Funnel default / Cloudflare / Local + copyable MCP URL) & Windows Auto-Startup toggle (`GET/PUT /api/system/autostart`).
4. **Dedicated Multi-Account Page (`#tab-accounts`):**
   - Top bar with routing strategy control (`Priority Failover`, `Round Robin`, `Pinned Account`), `Verifikasi Semua Akun` button, and `+ Tambah Akun` CTA.
   - Account cards/table with initial avatar, label, `auth_user`, tier pill (`Pro`/`Plus`/`Free`), status badge (`Active`/`Cooldown`/`Auth Error`/`Disabled`), concurrency (`in_flight/max`), soft limits, and functional row actions: `Sync`, `Edit Limit/Label`, `Clear Cooldown`, `Enable/Disable`, `Pin`, `Hapus`.
5. **Dedicated Account Usage & Limit Monitor (`#tab-usage`):**
   - Range filter pills (`1j`, `24j`, `7h`, `30h`), Account filter dropdown, Status filter (`Semua`, `200 OK`, `429 Limit`, `401 Auth`), plus `Ekspor JSON` and `Ekspor CSV` buttons.
   - **Per-Account Quota Progress Cards** (Finexy *Monthly Spending Limit* bar style): progress bar with dynamic color (<70% teal, 70-89% amber, >=90% or cooldown rose), live countdown timer for active cooldowns, soft-limit auto-switch indicator, and quick `Edit Limit` / `Clear Cooldown` action.
   - **Traffic & Rate-Limit Bar Chart** (grouped bars: Sukses vs 429 vs Error, titled with explicit question).
   - **Recent Limit & Request Events Table** (Time, Account, Model, Status, Latency, In/Out Chars, Note).

## 5. Micro-Interactions & Resilience (`taste-skill` + `antislop`)
- Interactive cards lift `2px` on hover (`transition: transform 150ms ease, border-color 150ms ease`); buttons step cleanly on hover and `scale(0.985)` on `:active`.
- Full keyboard support: visible `2px solid var(--accent-solid)` focus-visible outline, `Escape` closes modals, dropdowns, and mobile drawer, returning focus to trigger element.
- Reduced motion respected (`@media (prefers-reduced-motion: reduce)`).
- Real-time SSE updates (`account_usage_updated`, `account_cooldown`, `account_health_changed`, `models_synced`, `approval_required`, `tunnel_updated`, `autostart_updated`) patch live UI state without full-page flicker.
