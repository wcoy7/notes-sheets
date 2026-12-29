# Changelog

All notable changes to Omabinder are documented in this file.

## [Unreleased]

## [0.10.2] - 2026-12-29

### Added

- **Kanban card editor & metadata:** Rich summary editor, due date + follow-up date fields, 6-color flags (`Urgent`, `High`, `Follow Up`, `Ready`, `Info`, `Review`), card accent colors, Live Share `@assignee` badges, and clickable cross-document links (`↗`) integrated with `[[wiki links]]` backlinks.

### Fixed

- **Omarchy bar widget icon:** Fixed `BarWidget.qml` `showIcon` setting lookup so `Plugin CI` passes and the Omabinder icon renders by default.
- **Release publishing:** Added `if: always()` on `Publish GitHub Release` in `.github/workflows/release.yml` so Linux & Windows releases publish even when GitHub's macOS hosted runners time out.

### Security

- **Fail-closed install provenance:** `bin/install` now requires GitHub CLI (`gh`) and always verifies `gh attestation verify` before installing a release binary. The `OMABINDER_ALLOW_UNATTESTED` digest-only fallback is removed, matching the in-app updater.

### Fixed

- **Staging directory owner check:** `src/updater.rs` compares the staging directory against the running process UID instead of `$HOME`'s owner, so private update staging works in containers and CI.
- **Plugin CI shellcheck:** `bin/test`, `bin/format`, and `bin/install` satisfy ShellCheck style and info rules used by Plugin CI.
- **Plugin CI markdown and spelling:** Markdown files satisfy markdownlint, `wrangler.toml` matches `.editorconfig` indent, `_typos.toml` allows intentional identifiers, and `.editorconfig-checker.json` restores the `src/` exclude that editorconfig-checker 4 no longer reads from `.ecrc`.

## [0.10.0] - 2026-12-28

### Added

- **Live Share (E2E Co-Editing)** (`src/collab.rs`): Distinct colored peer avatar chips in the title bar, typing indicators, Last-Write-Wins cell sync, invite links (`omabinder://join/<room>#<key>`), and direct LAN TCP host/join encrypted with ChaCha20 + HMAC-SHA256.
- **Cloudflare Workers Free Plan Relay** (`relay/cloudflare/`, orphan `cloudflare` branch): SQLite-backed Durable Object WebSocket Hibernation blind relay.

### Security

- **Live Share hardening:** Bounded frame reads (`read_bounded_line`, 64 KiB max), `MAX_PEERS = 32` cap, 60-second socket read timeouts, and `ReplayGuard` nonce/header deduplication.
- **PostgreSQL DSN injection fix:** Replaced string-formatted connection string in `src/datasource.rs` with `postgres::Config::new()` builder methods.
- **SQL identifier quoting:** Added `quote_sql_ident()` to `ReportJoin::to_sql_clause()` in `src/report.rs`.
- **Cloudflare relay hardening:** Added `OMABINDER-ENC-V1:` prefix validation, `MAX_PEERS_PER_ROOM = 64` cap, and per-socket rate limiting (30 msgs/sec).
- **Skill install symlink guard:** `install_bundled_skill()` in `src/ai.rs` refuses to overwrite symlinks.

## [0.9.0] - 2026-12-28

### Added

- **Crystal Reports parity Phases 1–3** (`src/report.rs`, `src/report_engine.rs`, `src/report_ui.rs`):
  - Multi-level nested grouping (`GroupSpec` / `build_nested_groups`).
  - Stateful Running Totals (`RunningTotalDef` / `eval_running_totals`, reset on group/page/never).
  - Section pagination & conditional formatting flags (`keep_together`, `new_page_before`, `new_page_after`, `suppress_blank`, `can_grow`, `suppress_if`, positive/negative colors).
  - **Cross-Tab** matrix control & engine with row/column/grand totals.
  - **Embedded Subreports** (`ReportControlKind::Subreport` / `filter_subreport_rows`).
  - **UDM-backed SQL JOIN builder** (`suggest_joins_from_udm` / `build_joined_sql`).
  - **Snap-to-grid coordinate controls** (`←` `→` `↑` `↓`, `W−`, `W+`).
- **Multi-page Vector PDF 1.4 Report Exporter** (`render_vector_report_pdf`) with repeating table headers, `Page X of Y` footers, vector 1D/2D barcodes, and vector Cross-Tab matrices.
- **Live preview & HTML export rendering** for Cross-Tabs, Subreports, Running Totals, nested groups, and SQL JOINs.
- **Hyprland native OS fullscreen hook** (`hyprctl dispatch fullscreen 0`) wired into Slide Deck presentation mode.
- **Cross-platform tray & macOS Hide-from-Dock helper** (`src/tray.rs`) using `plutil` (`LSUIElement`) without `unsafe`.
- **macOS Gatekeeper docs:** Documented `xattr -d` / `xattr -dr` quarantine removal in `README.md` and `gh-pages`.

### Fixed

- **GitHub CodeQL alerts (#1–#4):** Added `permissions: contents: read` to `.github/workflows/test.yml` and replaced literal empty password strings in the SQLite unit test in `src/datasource.rs`.

## [0.8.0] - 2026-12-28

### Added

- **Calendar / Planner document type** (`src/calendar.rs`, `src/calendar_state.rs`, `src/calendar_view.rs`) with monthly grid, day selection, agenda sidebar, add/toggle/delete events, month navigation, Markdown & PDF export, and wiki-link backlinks.
- **Freeform Canvas / Whiteboard document type** (`src/canvas.rs`, `src/canvas_state.rs`, `src/canvas_view.rs`) with color-coded sticky notes, move/recolor/delete controls, SVG & PDF export, and wiki-link backlinks.
- **Multi-sheet tabs, Pivot Summary & Sparklines** (`subsheets` tab bar, `Col −` / `Col +` width buttons, `Pivot Summary` grouped by column A, and `=SPARKLINE(range)` Unicode block chart formula).
- **Report Writer barcode controls** (`Barcode Format` cycling all 10 formats and `Set BC Value` updating from the formula bar).
- **Slide Deck image attachments** (`Attach Image` / `Clear Image` ribbon buttons, editor badge, and presentation overlay indicator).
- **Encrypted Backup & Restore (`.enc`)** (`src/crypto.rs`) with pure-Rust ChaCha20 + HMAC-SHA256, OS entropy (`/dev/urandom`), PBKDF2-HMAC-SHA256 (120,000 rounds), authenticated header prefix, and `0o600` file permissions on Unix.
- **Print Preview zoom controls** (`−` / `%` / `+`, 50%–200%).
- **macOS Intel (`x86_64`) release target** in `.github/workflows/release.yml` alongside `macos-aarch64`, `linux-x86_64`, `linux-aarch64`, and `windows-x86_64`.

### Fixed

- **macOS traffic-light title bar inset:** Added `76px` left inset on `sidebar()` header and `qat_bar()` (when sidebar is hidden) so controls no longer overlap native close/minimize/zoom buttons.
- **Security hardening:** Sanitized export filenames against path traversal (`platform::sanitize_filename`), replaced `--ignore-missing` checksum validation with explicit digest parsing on Linux/macOS/Windows, replaced PowerShell `Expand-Archive` interpolation with safe pure-Rust `zip` extraction, and added `is_encrypted()` pre-checks on backup restore.

## [0.7.0] - 2026-12-28

### Added

- **Kanban / Task Board document type** (`src/kanban.rs`, `src/kanban_state.rs`, `src/kanban_view.rs`) with **To Do / In Progress / Done** columns, quick-add input, move/delete controls, due dates, Markdown & PDF export, and context-aware **Board** ribbon.
- **Cross-document `[[wiki links]]` & backlinks** (`src/links.rs`) scanning Notes, Slide Decks, Flash Cards, and Kanban boards.
- **Native pure-Rust PDF 1.4 export** (`src/pdf.rs`) for every document type via **File → Export PDF** and `Ctrl+K` → **Export PDF**.
- **Pure-Rust barcode & QR Code engine (`src/barcode.rs`)** supporting 10 formats across Spreadsheets, Report Writer (live preview + inline SVG HTML export), and Markdown Notes.
- **Spell checker** (`src/spell.rs`) with Damerau-Levenshtein suggestions and optional system dictionary loading, plus `THIRD_PARTY_LICENSES.md`.
- **Online Templates** (`src/online_templates.rs`) backed by the community `templates` branch.
- **AI Agents, Skills & MCP** (`src/ai.rs`, `skills/omabinder/SKILL.md`) with cross-platform CLI agent discovery, one-click skill installer, `--list`/`--agents`/`--install-skill`, and stdio JSON-RPC 2.0 MCP server (`--mcp`).
- **UDM (Unified Data Model / ER Diagram)** (`src/udm.rs`, `src/udm_state.rs`, `src/udm_view.rs`) with SQLite, any-dialect SQL DDL, and CSV scanners plus SVG & Mermaid export.
- **Global search, About dialog, full binder JSON backup/restore, and native OS paths** (Linux/macOS/Windows).
- **Flash Cards upgrades** (reorder, `Got It`/`Again` mastery scoring, CSV/TSV import & export), **Slide Deck HTML slideshow export & presenter notes**, and **Markdown Notes HTML export, tables, & checklists**.

## [0.6.0] - 2026-12-28

### Added

- **Flash Cards document type** (`src/cards.rs`, `src/cards_state.rs`, `src/cards_view.rs`) with dual-sided Front/Back editor, Fisher-Yates shuffle, interactive flip study mode (`Space`/`Enter` to flip, `Left`/`Right` to navigate, `Esc` to exit), and context-aware **Cards** ribbon.
- **GitHub Sigstore build provenance attestations** (`actions/attest-build-provenance@v2`) in `.github/workflows/release.yml` for all 4 release targets.

### Security

- **Independent update verification:** `src/updater.rs` and `bin/install` now validate trusted GitHub download URLs, enforce HTTPS/TLS 1.2, verify `gh attestation verify` against `wcoy7/omabinder` before trusting archives or checksums, and extract with `--no-same-owner`.
- **Private staging directory:** `src/updater.rs` replaces predictable temp paths with random 128-bit `0700` staging directories (verified owner-only, non-symlink, safe Rust UID check, RAII cleanup) and `create_new(true)` exclusive file writes.

## [0.5.0] - 2026-12-27

### Added

- **Slide Deck (Presentation) document type** (`src/deck.rs`, `src/deck_state.rs`, `src/deck_view.rs`) with 4 layouts (**Title**, **Bullets**, **Two Col**, **Blank**), 5 themes (**Obsidian**, **Emerald**, **Slate**, **Paper**, **Midnight**), speaker notes drawer, slide thumbnail rail, context-aware **Presentation** ribbon, and full-screen presenter mode.
- **Context-aware Markdown Notes ribbon** (`File | Format | Insert | Markdown | View`) with headings, formatting, blocks, image insert, source toggle, and `.md` copy/export/import.
- **Cross-platform release builds** for Linux `x86_64`, Linux `aarch64`, Windows `x86_64`, and macOS `aarch64`.

## [0.3.1] - 2026-12-27

### Fixed

- **File tab behavior:** Clicking **File** now opens the **File** ribbon tab (`New`, `Save`, `Duplicate`, `Delete Sheet`, `Templates`, `Import QFX`, `Export CSV`, `Cloud Sync`, and **Options & Updates**) instead of replacing the window with the full-screen `< Back to Sheet` Backstage view.
- Added **File** ribbon access inside Notes and fixed heading/button spacing in Backstage **Recent Sheets**.

## [0.3.0] - 2026-12-27

### Added

- **File → New dialog** with selectable **Folder**, **Name** input, and item **Type**.
- **Built-in update checker and self-updater** (`src/updater.rs`) with silent startup checks, **File → Options & Theme → Updates**, and `Ctrl+K` → **Check for Updates**.
- **Persistent menu bar** when viewing Notes.
- **Updates** documentation in `README.md`.

## [0.2.0] - 2026-12-27

### Added

- New 512×512 Omabinder app icon (`share/omabinder.png` and `preview.png`).
- `bin/install` and `bin/uninstall` scripts for quick prebuilt Linux installation and removal.

### Fixed

- Fixed `gh release create` missing `--repo` in `.github/workflows/release.yml`.

## [0.1.0] - 2026-12-27

### Added

- Initial Omabinder release with prebuilt Linux `x86_64` and `aarch64` archives and `SHA256SUMS.txt`.
- Omarchy shell bar widget plugin (`manifest.json`, `BarWidget.qml`, `tests/`, `bin/test`, `bin/format`).
- Configurable **Shared Folder Name** in **File → Cloud Sync**.
- Removed legacy Notes Sheets / OmaNotes migration code.
