# Omabinder

**Omabinder** keeps notes, spreadsheets and reports together for [Omarchy](https://omarchy.org). It's a native, GPU-rendered Rust app built on [Rune](https://github.com/anomalyco/rune), paired with an optional Omarchy shell bar widget to launch it straight from your bar.

The original concept comes from Taylor at Laravel and the [Laravel Tables](https://tables.laravel.com) project. See [Credits](#credits).

---

## Key Features

- **Rich Markdown Notes** — Headings, lists, quotes, code blocks, tables, task checklists (`- [ ]` / `- [x]`), font/color controls, inline images, live Markdown source view, context-aware ribbon, spell check, and `.md` / `.html` export.
- **Spreadsheets & Formulas** — Fast native grid with 75+ Excel-compatible functions, interactive formula point mode, cycle detection, AutoFilter, row grouping, conditional formatting, and data validation.
- **Slide Decks (Presentations)** — 4 layouts (`Title`, `Bullets`, `Two Col`, `Blank`), 5 themes, slide thumbnail rail, speaker notes drawer, context-aware **Presentation** ribbon, full-screen presenter mode, and standalone HTML slideshow export.
- **Flash Cards** — Dual-sided Front/Back editor, card reorder, shuffle, interactive flip study mode (`Space`/`Enter` to flip, `Left`/`Right` to navigate), `Got It` / `Again` scoring, and CSV/TSV import & export.
- **10 Pure-Rust Barcodes** — Code 39, Code 128-B, QR Code, EAN-13, UPC-A, ITF-14, Codabar, Data Matrix, PDF417, and Aztec Code across spreadsheet formulas, Report Writer (live preview + inline `<svg>` HTML export), and Markdown fenced blocks.
- **Live Charts** — Donut, Grouped, Bar, H-Bar, Line, and Share charts that update live as cells change.
- **Banded Report Writer & SQL** — Design, Preview, and SQL modes with 5 templates, aggregations, embedded charts, and printable HTML/JSON export.
- **Data Sources & File Imports** — SQLite, PostgreSQL, MySQL, SQL Server, optional ODBC, REST/JSON/CSV, Excel (`.xlsx`/`.xls`), Apple Numbers (`.numbers`), and QFX/OFX bank statements.
- **Online Templates** — Browse and install community templates from the [`templates` branch](https://github.com/wcoy7/omabinder/tree/templates) inside **File → Templates**, and publish your own via Pull Request.
- **Spell Checker & Binder Tools** — Pure-Rust Damerau-Levenshtein spell checker (with optional system dictionary loading), full-text search across every item type, **File → About**, and full binder JSON backup & restore.
- **Cloud Folder Sync** — Local-first 3-way sync with Nextcloud, Syncthing, Dropbox, Google Drive, OneDrive, and others, plus a configurable **Shared Folder Name** in **File → Cloud Sync**.
- **AI Agents, Skills & MCP** — Auto-detects installed CLI agents (`claude`, `codex`, `gemini`, `aider`, `opencode`, `llm`, `ollama`), bundles [`skills/omabinder/SKILL.md`](skills/omabinder/SKILL.md), and exposes a headless CLI + JSON-RPC 2.0 MCP server over stdio.
- **Live Share (E2E Co-Editing)** — Real-time peer presence, distinct colored cursors/avatar chips, typing indicators, LWW cell sync over LAN (`Host LAN` / `Join Room` in **File → Cloud Sync**), invite links (`omabinder://join/<room>#<key>`), and an optional blind **Cloudflare Durable Object WebSocket Hibernation relay** (`relay/cloudflare/`) that runs on the Cloudflare Workers Free plan. Every frame is ChaCha20 + HMAC-SHA256 encrypted before leaving your device.
- **Built for Omarchy (plus macOS & Windows)** — Live-follows your Omarchy theme, tiles cleanly in Hyprland (`class:omabinder`), uses the XDG portal file picker and `wl-copy`/`wl-paste`, stores data in OS-native paths on Linux/macOS/Windows, and includes an optional Omarchy bar widget plugin.

## AI, Skills & MCP

Omabinder connects cleanly to whichever AI agent you already have installed on **Omarchy (Linux)**, **macOS**, or **Windows**:

- **In-app:** Open **File → Options & Theme → AI Agents & Skills** to pick a detected CLI agent, run prompts with your active Note, Sheet, Slide Deck, or Flash Cards as context, or click **Install Skill (SKILL.md)**.
- **Install the bundled skill:** Writes [`skills/omabinder/SKILL.md`](skills/omabinder/SKILL.md) to `~/.agents/skills/omabinder/SKILL.md` so any agent immediately knows every document type, formula, barcode format, data path, and template schema.

```sh
omabinder --agents          # list detected AI CLI agents (JSON)
omabinder --install-skill   # install SKILL.md into ~/.agents/skills/omabinder/
omabinder --list            # list all binder items (JSON)
omabinder --mcp             # start stdio MCP server (list/read/create/spell-check)
```

---

## Install

### Option A: Quick install on Omarchy (2 steps)

Installing via `omarchy plugin add` only installs the **bar widget launcher** — it does **not** automatically install the Omabinder desktop app. Run both steps:

**Step 1 — Install and enable the bar widget plugin:**

```sh
omarchy plugin add https://github.com/wcoy7/omabinder.git --enable
```

**Step 2 — Install the desktop app (prebuilt binary, `.desktop` entry, and icon):**

```sh
~/.config/omarchy/plugins/io.github.wcoy7.omabinder/bin/install
```

*(Already added the plugin earlier? Run `git -C ~/.config/omarchy/plugins/io.github.wcoy7.omabinder pull` before Step 2.)*

`bin/install` requires GitHub CLI (`gh`) so it can verify the release archive's build provenance attestation independently of `SHA256SUMS.txt`. If `gh` is missing, install it with `omarchy pkg add github-cli` and re-run the installer. The script detects your architecture (`x86_64` or `aarch64`), downloads the matching release archive and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/wcoy7/omabinder/releases/latest), verifies the GitHub attestation and checksum, and installs:

| What | Where |
| --- | --- |
| Binary | `~/.local/bin/omabinder` |
| Launcher entry | `~/.local/share/applications/omabinder.desktop` (open it with `Super + Space`) |
| Icon | `~/.local/share/icons/hicolor/512x512/apps/omabinder.png` |
| Sheets, notes, folders, templates, sync state | `~/.local/share/omabinder/` |
| Settings (UI prefs, data sources) | `~/.config/omabinder/` |

Click **Omabinder** in your bar or open it from the Apps menu (`Super + Space`).

### Option B: Build from source on Omarchy

1. Install Rust (1.99 or newer) and build tools on Omarchy:

```sh
omarchy pkg add rust make git openssl pkgconf
rustc --version
```

*(If Arch's packaged Rust is older than 1.99, install `rustup` via `omarchy pkg add rustup && rustup default stable`.)*

1. Clone and build:

```sh
git clone https://github.com/wcoy7/omabinder.git omabinder
cd omabinder
make install
```

`make install` builds a release binary and installs it **for your user only** into `~/.local` with no `sudo`. `make test` runs the Rust test suite. Set `PREFIX=` to install somewhere other than `~/.local`.

**ODBC connector (optional).** It needs unixODBC, which Omarchy doesn't ship by default:

```sh
omarchy pkg add unixodbc
make install FEATURES=odbc
```

### macOS (Apple Silicon & Intel)

Prebuilt archives are available for both `macos-aarch64` (Apple Silicon) and `macos-x86_64` (Intel) on [GitHub Releases](https://github.com/wcoy7/omabinder/releases/latest).

Because release binaries are currently ad-hoc signed (without an Apple Developer ID / notarization yet), macOS Gatekeeper may block the first launch. Remove the quarantine attribute once before running:

```sh
# For the extracted binary:
xattr -d com.apple.quarantine /path/to/omabinder

# Or if installed as an app bundle:
xattr -dr com.apple.quarantine /Applications/Omabinder.app
```

*(You can also allow it via **System Settings → Privacy & Security → Open Anyway**.)*

### Bar widget plugin details

**Dependencies:** Omarchy 4.5 / 4.6+ shell and the `omabinder` binary installed above.

You can customize `label`, `tooltip`, and `onClick` in `shell.json` (defaults match `manifest.json`). Shell plugins run unsandboxed inside the long-lived `omarchy-shell` process.

Run the plugin checks with `bin/test` and format QML, bash, `manifest.json`, and Markdown with `bin/format`.

---

## Updates

Omabinder checks GitHub Releases silently on startup and notifies you if a newer version is available.

- **Check manually:** Open **File → Options & Theme → Updates** and click **Check for Updates** (or press `Ctrl+K` and run **Check for Updates**).
- **Install from inside the app (Linux):** When an update is found, click **Download & Install**. Omabinder downloads the matching release archive (`x86_64` or `aarch64`), verifies the GitHub build provenance attestation with `gh` and the `SHA256SUMS.txt` checksum, atomically replaces the running binary, and prompts you to restart. In-app updates also require GitHub CLI (`github-cli`); the updater aborts if `gh` is missing or the attestation fails.
- **Update from the terminal:** You can also pull the plugin and re-run `bin/install` at any time:

```sh
git -C ~/.config/omarchy/plugins/io.github.wcoy7.omabinder pull
~/.config/omarchy/plugins/io.github.wcoy7.omabinder/bin/install
```

*(Your sheets, notes, and settings in `~/.local/share/omabinder` and `~/.config/omabinder` are always kept.)*

---

## Uninstall

Remove the desktop app and bar widget plugin:

```sh
~/.config/omarchy/plugins/io.github.wcoy7.omabinder/bin/uninstall
omarchy plugin remove io.github.wcoy7.omabinder
```

*(If you didn't install the plugin, run `make uninstall` from your cloned `omabinder` folder, or remove `~/.local/bin/omabinder`, `~/.local/share/applications/omabinder.desktop`, and `~/.local/share/icons/hicolor/512x512/apps/omabinder.png`.)*

Your sheets, notes, and settings are kept. To remove them as well:

```sh
rm -rf ~/.local/share/omabinder ~/.config/omabinder
```

---

## On Omarchy

- **Theme.** The **Omarchy** skin (the default) paints the app from `~/.local/state/omarchy/current/theme/colors.toml`: background, foreground, accent, muted, red, and light or dark mode. It re-themes within a second or two of `omarchy theme set`, with no restart. Pick another skin from the palette button to opt out.
- **Hyprland.** The window's app id is `omabinder`, so window rules can match `class:omabinder`. In a tiled, half-width window the sidebar hides itself and the status bar compacts; widen the window and the sidebar comes back.
- **Files.** File and folder pickers go through the XDG desktop portal, the same dialog the rest of Omarchy uses. CSV and print exports land in your XDG Downloads folder.
- **Clipboard.** Copy and paste use `wl-copy` / `wl-paste`, so cells paste into other apps and back.
- **Sync.** Point it at a folder carried by Nextcloud, Syncthing, Dropbox or similar, and your sheets sync across machines with 3-way merging and keep-both on conflicts. Set your preferred subfolder name in **File → Cloud Sync → Shared Folder Name** (defaults to `Omabinder`).

---

## Features

### Notes: A Full Markdown Editor

Pick **New → Note** to get a document beside your sheets, in the same folders and sync.

- **Formatted as you type.** Headings, bulleted and numbered lists (Tab and Shift+Tab nest them), quotes, code blocks, dividers, links and inline code, with a paragraph-style menu and toolbar.
- **Full font control.** Any installed font family, any size (Ctrl+[ and Ctrl+] step it), bold, italic, underline, strikethrough and text colour (twelve swatches or any hex colour). Each applies to the selection, or to what you type next. Each note also has its own default font, size, line spacing and page width.
- **Images inline.** Paste a screenshot or a copied image with Ctrl+V, paste image files from the file manager, or use the image button. Images are stored inside the note, so they sync and export with it, and S, M, L and Fit resize the selected image.
- **Markdown underneath.** Notes are saved as Markdown. Fonts and colours are written as `<span style>` tags that other Markdown apps also understand. Switch to **Markdown** in the status bar to edit the source directly, copy a note as Markdown, export it to a `.md` file with its images in a folder beside it, or import a `.md` file and the local images it links.
- **Autosave.** Changes are saved a moment after you stop typing, and when you switch notes.

### Formula Engine (75+ Functions)

Full tokenizer, recursive-descent parser, cycle detection (`#CYCLE!`), relative/absolute reference shifting (`$A$1`, `$A1`, `A$1`), **interactive point mode** (navigate and select cell/range references with arrow keys while editing a formula), and all your favorite error messages (`#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`, `#N/A`, `#NUM!`, `#ERROR!`).

- **Math & Stats:** `SUM`, `SUMSQ`, `AVERAGE`/`AVG`, `MIN`, `MAX`, `PRODUCT`, `COUNT`, `COUNTA`, `COUNTBLANK`, `MEDIAN`, `MODE`, `RANK`, `STDEV`, `STDEV.P`, `VAR`, `SUMPRODUCT`, `ABS`, `SIGN`, `SQRT`, `POWER`, `MOD`, `INT`, `TRUNC`, `ROUND`, `ROUNDUP`, `ROUNDDOWN`, `FLOOR`, `CEILING`, `PI`, `SIN`, `COS`, `TAN`, `EXP`, `LN`, `LOG10`, `LOG`, `LARGE`, `SMALL`, `RAND`, `RANDBETWEEN`
- **Conditional:** `COUNTIF`, `SUMIF`, `AVERAGEIF`, `COUNTIFS`, `SUMIFS`, `AVERAGEIFS`, `MAXIFS`, `MINIFS`
- **Logic:** `IF`, `IFS`, `SWITCH`, `AND`, `OR`, `NOT`, `XOR`, `IFERROR`, `IFNA`, `TRUE`, `FALSE`
- **Lookup & Reference:** `VLOOKUP`, `HLOOKUP`, `XLOOKUP`, `INDEX`, `MATCH`, `ROW`, `COLUMN`, `ROWS`, `COLUMNS`, `CHOOSE` *(yes, `XLOOKUP` is here—we're civilized)*
- **Date & Time:** `DATE`, `YEAR`, `MONTH`, `DAY`, `DAYS`, `EDATE`, `EOMONTH`, `WEEKDAY`, `NETWORKDAYS`, `HOUR`, `MINUTE`, `TODAY`, `NOW`
- **Text:** `CONCAT`, `CONCATENATE`, `TEXTJOIN`, `TEXT`, `LEFT`, `RIGHT`, `MID`, `LEN`, `LOWER`, `UPPER`, `PROPER`, `TRIM`, `SUBSTITUTE`, `FIND`, `SEARCH`, `VALUE`, `REPT`, `EXACT`
- **Financial:** `PMT`, `FV`, `PV`, `NPV` *(for pretending you understand amortization)*
- **Info:** `ISBLANK`, `ISNUMBER`, `ISTEXT`, `ISERROR`, `ISNA`, `ISLOGICAL`

### Modern Ribbon, Backstage, Themes & Radial Menu

DevExpress-inspired workspace chrome that stays out of your way until you need it:

- **Customizable Ribbon & Quick Access Toolbar (QAT):** Switch between **Full Ribbon**, **Icons Only**, and **Hidden** modes. Customize which commands appear on the ribbon and QAT.
- **Tabs:** **File** (opens full-pane **Backstage View**), **Home**, **Insert**, **Formulas**, **Data**, and **View**.
- **Backstage View:** Recent Sheets (with **New Sheet** and **New Report** actions), Templates, Import & Export, Cloud Sync, and Options & Theme.
- **Follows your Omarchy theme:** the **Omarchy** skin (the default) paints the app from your current Omarchy theme and switches live with it. Five built-in skins too: **Sage**, **Blue**, **Slate**, **Plum**, and **Dark**.
- **KeyTips & Command Palette:** Keyboard-driven ribbon navigation and quick command search.
- **Radial Menu:** Quick contextual access to common actions right from the canvas.
- **Customizable Status Bar:** Live selection stats, Reports shortcut, Page Setup/Scaling indicator, view toggles, and zoom controls.

### Banded Report Writer Studio & SQL Editor

Create new reports directly from the **New** menu (**Spreadsheet** or **Report** in the sidebar, QAT, Insert, and File tabs) or from Backstage **Recent Sheets → New Report**.

- **3 Studio Modes:**
  - **Design:** Banded layout editor with `Report Header`, `Page Header`, `Group Header #1`, `Details`, `Group Footer #1`, `Report Footer`, and `Page Footer`.
  - **Preview:** Paginated print preview with live data, multi-level groups, subtotals, KPI summary cards, and **Portrait** / **Landscape** orientation.
  - **SQL:** Raw SQL editor with presets and **live syntax highlighting**.
- **5 Report Templates:** **Income Statement**, **Account Statement**, **Packing List**, **Sales Dashboard**, and **Blank Banded**.
- **Field & Report Explorers:** Drag/insert sheet or database fields plus special fields (`Page Number`, `Page N of M`, `Total Page Count`, `Print Date`, `Report Title`, `Record Number`, `Record Count`, `Group Name`), aggregations (`Sum`, `Avg`, `Count`, `Min`, `Max`), and embedded report charts (`Bar`, `H-Bar`, `Line`, `Pie`).
- **Import & Export:** Export reports to **printable HTML** (with vector/bar charts), save/load report definitions as `.json`, and best-effort import of OLE2 Crystal Reports (`.rpt`) files.

### External Database Connectors & Data Sources

Bind sheets and reports directly to external data via the **Data Sources** dialog:

- **Databases:** **SQLite**, **SQL Server**, **PostgreSQL**, **MySQL**, **ODBC**
- **Web & Flat Files:** **REST / JSON / CSV** (URL or local file path)
- **Workbook:** Active or named sheet

### Pro Grid Features, AutoFilter & Formatting

TableView- and DevExpress-inspired data tools built right into the spreadsheet grid:

- **Excel-Style AutoFilter:** Header dropdowns with **multi-column filtering**, sorting, and clear/reset controls.
- **Row Grouping & Summaries:** Group rows by column(s), collapse/expand groups, and view per-column footer summaries.
- **Excel Data Types & Input Helpers:** Choice dropdown menus and a built-in **calendar date picker**.
- **Formatting & Alignment:** Bold, italic, text/fill colors, vertical alignment, fixed number format selector, styles gallery, and **conditional formatting**.
- **Column Chooser & Data Validation:** Show/hide columns and enforce cell validation rules.
- **Page Setup & Printing:** Page scaling, orientation, **print area**, and full-screen **Print Preview**.

### 14 Editable Templates (Because Starting From A1 Is Scary)

Open the **Templates** gallery at the bottom of the sidebar or from Backstage. Click any card to spin up a new sheet, click **Edit** to customize its defaults right in the grid (categories, budget amounts, formulas, colors, charts), hit **Save Current as Template** to save your own, or click **Restore Defaults** to reset.

| Category | Templates |
| --- | --- |
| **Finance** | **Monthly Budget**, **Biweekly Budget** *(2-paycheck summary)*, **Savings Plan**, **Investment Monitoring**, **Debt Payoff**, **Net Worth**, **Subscriptions**, **Checkbook Register** |
| **Work** | **Freelance Invoice**, **Project Tracker** |
| **Personal** | **Recipes** *(live servings scaler!)*, **Trip Planner** *(Lisbon in April)*, **Habit Tracker** *(7-day grid)*, **Fitness & Macros** |

### Live GPU-Rendered Charts

Charts pull directly from evaluated formula values—change a cell, watch the chart react in real time. Click the chart type pill to cycle through:

- **Donut** — Smooth vector ring chart with hollow total and percentage legend.
- **Grouped** — Side-by-side Budget vs. Actual bars around a true `$0.00` axis.
- **Bar** — Classic vertical rounded bars.
- **H-Bar** — Horizontal progress-style bars.
- **Line** — Dot-and-stem trend view.
- **Share** — Proportional multi-color breakdown bar with % legend.

### File Imports & Exports

- **Excel (`.xlsx` / `.xls`):** Native import via `calamine` (pure Rust).
- **Apple Numbers (`.numbers`):** Built-in `.numbers` parser.
- **QFX / OFX Bank Import:** Pure-Rust parser for both OFX 1.x SGML and OFX 2.x XML—auto-sorts chronologically, decodes HTML entities, auto-guesses categories, skips duplicates on re-import, and wires live running balance formulas (`=H{prev}-F{row}+G{row}`).
- **CSV Export:** One-click export of the active sheet to CSV.
- **HTML & JSON (Reports):** Export printable HTML reports or save report definitions as `.json`.

### Folders, Smart Folders & Cloud Folder Sync

Organize sheets like notes and keep them synced without proprietary lock-in:

- Click the **New Folder** icon in the sidebar header.
- Toggle **Make into Smart Folder** to dynamically collect sheets matching a keyword, tag, or cell value.
- Move sheets between folders from the **`•••`** menu. Deleting a folder safely leaves your sheets in **All Sheets**.
- **Local-First Folder Sync:** 3-way FNV-1a sync with a background worker that auto-detects **Nextcloud**, **Syncthing** (`~/Sync`), **Dropbox**, **pCloud**, **MEGA**, **OneDrive**, **Google Drive**, and **Proton Drive** folders from the sidebar Sync menu or Backstage.

### Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Arrow` / `Shift+Arrow` | Move / extend selection *(or navigate refs in formula point mode)* |
| `Tab` / `Shift+Tab` | Move right / left |
| `Enter` | Edit / commit active cell |
| Type any character | Start typing right into the cell |
| `Backspace` / `Delete` | Clear selected cells |
| `Ctrl+B` | Bold |
| `Ctrl+I` | Italic |
| `Ctrl+C` · `Ctrl+V` | Copy / Paste *(shifts relative formula refs!)* |
| `Ctrl+Z` | Undo |
| `Ctrl+Shift+Z` / `Ctrl+Y` | Redo |
| `Ctrl+N` | New Sheet |
| `Ctrl+K` | Search commands |
| `Ctrl+M` | Radial quick menu |
| `Esc` | Dismiss modal, popover, Backstage, Print Preview, or Report Writer |

---

## Development

```sh
cargo build                     # debug build
cargo test --locked
cargo run --release
```

### Headless snapshots

Debug builds can render PNG snapshots of built-in scenes without opening a window (release builds ignore `--snap`):

```sh
./target/debug/omabinder --snap lisbon.png --scene lisbon --size 1080x700 --scale 2 --settle
```

Available scenes:

- **Core & Templates:** `lisbon`, `budget`, `biweekly`, `checkbook`, `charts`, `formula`, `range`, `new-folder`, `templates`, `template-edit`, `sync-menu`
- **Ribbon & Customization:** `ribbon-icons`, `ribbon-hidden`, `ribbon-menu`, `ribbon-insert`, `ribbon-view`, `ribbon-data`, `ribbon-data-filter`, `customize-ribbon`, `customize-qat`
- **Data Grid & Print:** `data-autofilter`, `data-grouped`, `date-picker`, `grid-pro`, `col-chooser`, `page-setup`, `print-preview`
- **Backstage & Themes:** `devex-backstage`, `devex-palette`, `devex-radial`, `devex-keytips`, `devex-dark`, `devex-blue`
- **Reports & Data Sources:** `report-dashboard`, `report-statement`, `report-design`, `report-sql`, `data-sources`

---

## Credits

The concept comes from **Taylor at Laravel** and [Laravel Tables](https://tables.laravel.com). Thank you, Taylor, for the idea and the inspiration.

Omabinder is built for [Omarchy](https://omarchy.org). It is a community app, not an official part of Omarchy.

---

## License

[MIT](LICENSE). See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for third-party crate license references. Built with Rust, Rune, caffeine, and strong opinions about hairline grid borders.
