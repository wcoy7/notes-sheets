# Notes Sheets

> *What if Apple Notes, Excel, and Crystal Reports went to couples therapy, got their life together, and moved to Lisbon?*

**Notes Sheets** is a native, GPU-rendered spreadsheet and reporting app written in Rust on [Rune](https://github.com/anomalyco/rune). It launches faster than you can explain why `=VLOOKUP` broke again, doesn't ask you to subscribe to a cloud suite just to add two numbers, and refuses to judge you for that `$3.05` McDonald's charge.

No Electron. No bloat. Just a calm sidebar, a crisp customizable ribbon, a fast grid with pro-grade data tools, a built-in banded Report Writer, and external database connectors—all in one native binary.

The original concept comes from Taylor at Laravel and the [Laravel Tables](https://tables.laravel.com) project. See [Credits](#credits).

---

## Why Does This Exist?

Because sometimes you don't need an enterprise financial modeling cockpit to plan a weekend trip, track your groceries, or find out—*to the exact cent*—how fast your savings are evaporating. And when you *do* want SQL queries, banded reports, Excel imports, or AutoFilters, they're right there without switching apps.

You want:
- To open it and immediately start typing.
- A sidebar that feels like Apple Notes (complete with **Folders**, **Smart Folders**, search, and **Cloud Sync**).
- Formulas that actually work without turning your laptop fan into a jet engine.
- Pro grid tools, charts, printing, and reports that don't look like they escaped from 1998.

---

## Features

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
- **5 Built-in Themes:** **Sage**, **Blue**, **Slate**, **Plum**, and **Dark**.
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
Organize sheets like Apple Notes and keep them synced without proprietary lock-in:
- Click the **New Folder** icon in the sidebar header.
- Toggle **Make into Smart Folder** to dynamically collect sheets matching a keyword, tag, or cell value.
- Move sheets between folders from the **`•••`** menu. Deleting a folder safely leaves your sheets in **All Sheets**.
- **Local-First Folder Sync:** 3-way FNV-1a sync with background worker that auto-detects **OneDrive**, **Dropbox**, **iCloud Drive**, and **Google Drive** from the sidebar Sync menu or Backstage.

### Keyboard Shortcuts
| Shortcut | Action |
| --- | --- |
| `Arrow` / `Shift+Arrow` | Move / extend selection *(or navigate refs in formula point mode)* |
| `Tab` / `Shift+Tab` | Move right / left |
| `Enter` | Edit / commit active cell |
| Type any character | Start typing right into the cell |
| `Backspace` / `Delete` | Clear selected cells |
| `⌘B` / `Ctrl+B` | Bold |
| `⌘I` / `Ctrl+I` | Italic |
| `⌘C` / `Ctrl+C` · `⌘V` / `Ctrl+V` | Copy / Paste *(shifts relative formula refs!)* |
| `⌘Z` / `Ctrl+Z` | Undo |
| `⌘⇧Z` / `Ctrl+Shift+Z` / `Ctrl+Y` | Redo |
| `⌘N` / `Ctrl+N` | New Sheet |
| `Esc` | Dismiss modal, popover, Backstage, Print Preview, or Report Writer |

---

## Build & Run

Requires Rust (`1.99+`).

```sh
cargo test
cargo build --release
./target/release/notes-sheets
```

All your sheets, reports, folders, charts, and customized templates auto-save to:

- **Windows:** `%APPDATA%\NotesSheets\workbook.json`
- **macOS:** `~/Library/Application Support/NotesSheets/workbook.json`
- **Linux:** `$XDG_DATA_HOME/NotesSheets/workbook.json` (or `~/.local/share/NotesSheets/workbook.json`)

On Windows, the release build runs without a console window, embeds `assets/AppIcon.ico` via `build.rs` + `assets/app.rc` (using the Windows SDK's `rc.exe`), exports CSVs to `%USERPROFILE%\Downloads`, and opens native Windows file/folder pickers.

On macOS, window headers and the Report Writer toolbar automatically leave room for the native traffic-light window controls.

### Linux & Omarchy

Install for your user only — no `sudo`, nothing written outside your home directory:

```sh
scripts/install-linux.sh              # cargo build --release, then install
scripts/install-linux.sh --no-build   # install an existing target/release build
scripts/install-linux.sh --uninstall  # remove binary, launcher and icons (keeps your sheets)
```

| What | Where |
| --- | --- |
| Binary | `~/.local/bin/notes-sheets` |
| Launcher entry | `~/.local/share/applications/notes-sheets.desktop` (shows in the Omarchy app launcher) |
| Icon | `~/.local/share/icons/hicolor/<size>/apps/notes-sheets.png` |
| Sheets | `~/.local/share/NotesSheets/workbook.json` |
| Settings (UI prefs, data sources) | `~/.config/notes-sheets/` |

The ODBC connector needs unixODBC (`libodbc`). If it isn't installed, the installer builds without that one connector, so no system packages are required. To enable it, run `omarchy pkg add unixodbc` and re-run the installer. You can also build it by hand with `cargo build --release --no-default-features`.

All paths honour `XDG_DATA_HOME` / `XDG_CONFIG_HOME`. Prefs saved by older builds next to the workbook are picked up automatically.

On Linux the app:

- reports the Wayland `app_id` **`notes-sheets`**, so Hyprland window rules (`class:notes-sheets`) and the launcher entry match the window;
- opens file and folder pickers through the **XDG desktop portal** (the same dialog the rest of Omarchy uses);
- copies and pastes with **`wl-copy` / `wl-paste`** (falls back to `xclip` / `xsel` on X11);
- saves CSV / print exports to your XDG **Downloads** folder (`xdg-user-dir DOWNLOAD`);
- detects Nextcloud, Syncthing (`~/Sync`), Dropbox, pCloud, MEGA, OneDrive, Google Drive and Proton Drive folders for sheet sync.

**Omarchy theme skin.** On an Omarchy desktop a new **Omarchy** skin appears in the theme menu and is the default on first run. It paints the app from the live palette in `~/.local/state/omarchy/current/theme/colors.toml` (background, foreground, accent, muted, red, light/dark mode) and re-themes itself within a second or two of `omarchy theme set …` — no restart. Pick any of the built-in skins to opt out.

## Headless Mode (For Robots & Perfectionists)

Because Rune runs completely headless, you can render pixel-perfect PNG snapshots without even opening a window:

```sh
./target/debug/notes-sheets --snap lisbon.png --scene lisbon --size 1080x700 --scale 2 --settle
```

Available scenes:
- **Core & Templates:** `lisbon`, `budget`, `biweekly`, `checkbook`, `charts`, `formula`, `range`, `new-folder`, `templates`, `template-edit`, `sync-menu`
- **Ribbon & Customization:** `ribbon-icons`, `ribbon-hidden`, `ribbon-menu`, `ribbon-insert`, `ribbon-view`, `ribbon-data`, `ribbon-data-filter`, `customize-ribbon`, `customize-qat`
- **Data Grid & Print:** `data-autofilter`, `data-grouped`, `date-picker`, `grid-pro`, `col-chooser`, `page-setup`, `print-preview`
- **Backstage & Themes:** `devex-backstage`, `devex-palette`, `devex-radial`, `devex-keytips`, `devex-dark`, `devex-blue`
- **Reports & Data Sources:** `report-dashboard`, `report-statement`, `report-design`, `report-sql`, `data-sources`

---

## Credits

The concept for Notes Sheets comes from **Taylor at Laravel** and [Laravel Tables](https://tables.laravel.com). Thank you, Taylor, for the idea and the inspiration.

---

## License

Built with Rust, Rune, caffeine, and strong opinions about hairline grid borders.
