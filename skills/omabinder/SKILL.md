---
name: omabinder
description: Work with Omabinder binders — Markdown notes, spreadsheets with 75+ formulas, 10 barcode formats, banded reports, slide decks, flash cards, cloud sync, spell check, and community templates.
---

# Omabinder Skill

Omabinder is a native, cross-platform Rust app for **Omarchy (Linux)**, **macOS**, and **Windows** storing notes, spreadsheets, reports, slide decks, and flash cards together in one binder.

## Data Locations

| Platform | Settings | Binder Data |
| --- | --- | --- |
| **Linux / Omarchy** | `$XDG_CONFIG_HOME/omabinder` (`~/.config/omabinder`) | `$XDG_DATA_HOME/omabinder` (`~/.local/share/omabinder`) |
| **macOS** | `~/Library/Application Support/omabinder` | `~/Library/Application Support/omabinder` |
| **Windows** | `%APPDATA%\omabinder` | `%LOCALAPPDATA%\omabinder` |

## CLI & MCP Mode

Run `omabinder` headlessly from any agent:

- `omabinder --list` — list every item in the binder (JSON)
- `omabinder --agents` — list detected AI CLI agents on `PATH`
- `omabinder --install-skill` — install this `SKILL.md` into `~/.agents/skills/omabinder/SKILL.md`
- `omabinder --mcp` — start a JSON-RPC 2.0 MCP server over stdio exposing:
  - `omabinder_list_items`
  - `omabinder_read_item`
  - `omabinder_create_note`
  - `omabinder_create_deck`
  - `omabinder_create_cards`
  - `omabinder_spell_check`

## Document Types

1. **Spreadsheet (`Sheet`):** Grid with 75+ Excel-compatible functions, AutoFilter, row grouping, conditional formatting, validation, live charts (Donut, Grouped, Bar, H-Bar, Line, Share), CSV/Excel/Numbers/QFX imports.
2. **Markdown Note (`Sheet.note`):** Rich formatting, headings, lists, quotes, code blocks, tables, task checklists (`- [ ]` / `- [x]`), inline images, Markdown source view, `.md` and `.html` export.
3. **Report Writer (`Sheet.reports`):** Banded Design/Preview/SQL studio with 5 templates, aggregations, live barcode previews, and HTML/JSON export.
4. **Slide Deck (`Sheet.deck`):** Slides with `Title`, `TitleAndBullets`, `TwoColumn`, and `Blank` layouts; `Obsidian`, `Emerald`, `Slate`, `Paper`, and `Midnight` themes; speaker notes; full-screen presenter mode; standalone HTML slideshow export.
5. **Flash Cards (`Sheet.cards`):** Dual-sided `front`/`back` cards with reorder, shuffle, flip study mode, `Got It` / `Again` scoring, and CSV/TSV import & export.

## Barcodes (10 Pure-Rust Formats)

| Format | Spreadsheet Formula | Markdown Fence |
| --- | --- | --- |
| Code 39 | `=BARCODE39(text)` | ```` ```barcode-39 ```` |
| Code 128-B | `=BARCODE128(text)` | ```` ```barcode-128 ```` |
| QR Code | `=QRCODE(text)` | ```` ```qr ```` |
| EAN-13 | `=EAN13(digits)` | ```` ```ean-13 ```` |
| UPC-A | `=UPCA(digits)` | ```` ```upc-a ```` |
| ITF-14 | `=ITF14(digits)` | ```` ```itf-14 ```` |
| Codabar | `=CODABAR(text)` | ```` ```codabar ```` |
| Data Matrix | `=DATAMATRIX(text)` | ```` ```datamatrix ```` |
| PDF417 | `=PDF417(text)` | ```` ```pdf417 ```` |
| Aztec Code | `=AZTEC(text)` | ```` ```aztec ```` |

## Community Online Templates

Community templates live on the `templates` branch (`https://github.com/wcoy7/omabinder/tree/templates`):

- Add a `.md` or `.json` file under `templates/`.
- Register it in `index.json` (`id`, `name`, `category`, `author`, `kind`, `description`, `file`).
- Open a PR targeting the `templates` branch.
