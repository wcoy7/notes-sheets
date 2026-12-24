# Notes Sheets

> *What if Apple Notes and Excel went to couples therapy, got their life together, and moved to Lisbon?*

**Notes Sheets** is a native, GPU-rendered spreadsheet app written in Rust on [Rune](https://github.com/anomalyco/rune). It launches faster than you can explain why `=VLOOKUP` broke again, doesn't ask you to subscribe to a cloud suite just to add two numbers, and refuses to judge you for that `$3.05` McDonald's charge.

No Electron. No 400-tab ribbon UI designed by a committee of tax attorneys. Just a calm, sage-green sidebar, a crisp white grid, and a suspiciously powerful formula engine hiding behind a harmless smile.

---

## Why Does This Exist?

Because sometimes you don't need an enterprise financial modeling cockpit to plan a weekend trip, track your groceries, or find out—*to the exact cent*—how fast your savings are evaporating.

You want:
- To open it and immediately start typing.
- A sidebar that feels like Apple Notes (complete with **Folders**, **Smart Folders**, and search).
- Formulas that actually work without turning your laptop fan into a jet engine.
- Charts that don't look like they escaped from a 1998 PowerPoint presentation.

---

## Features (Surprisingly Serious)

### Formula Engine (50+ Functions)
Full tokenizer, recursive-descent parser, cycle detection (`#CYCLE!`), relative/absolute reference shifting (`$A$1`, `$A1`, `A$1`), and all your favorite passive-aggressive error messages (`#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`, `#N/A`, `#NUM!`, `#ERROR!`).

- **Math & Stats:** `SUM`, `SUMSQ`, `AVERAGE`/`AVG`, `MIN`, `MAX`, `PRODUCT`, `COUNT`, `COUNTA`, `COUNTBLANK`, `MEDIAN`, `STDEV`, `STDEV.P`, `VAR`, `SUMPRODUCT`, `ABS`, `SIGN`, `SQRT`, `POWER`, `MOD`, `INT`, `TRUNC`, `ROUND`, `ROUNDUP`, `ROUNDDOWN`, `FLOOR`, `CEILING`, `PI`, `SIN`, `COS`, `TAN`, `EXP`, `LN`, `LOG10`, `LOG`, `LARGE`, `SMALL`
- **Conditional:** `COUNTIF`, `SUMIF`, `AVERAGEIF`, `COUNTIFS`, `SUMIFS`
- **Logic:** `IF`, `IFS`, `SWITCH`, `AND`, `OR`, `NOT`, `XOR`, `IFERROR`, `IFNA`, `TRUE`, `FALSE`
- **Lookup & Reference:** `VLOOKUP`, `HLOOKUP`, `XLOOKUP`, `INDEX`, `MATCH`, `ROWS`, `COLUMNS`, `CHOOSE` *(yes, `XLOOKUP` is here—we're civilized)*
- **Text:** `CONCAT`, `CONCATENATE`, `TEXTJOIN`, `LEFT`, `RIGHT`, `MID`, `LEN`, `LOWER`, `UPPER`, `PROPER`, `TRIM`, `SUBSTITUTE`, `FIND`, `SEARCH`, `VALUE`, `REPT`, `EXACT`
- **Financial:** `PMT`, `FV`, `PV`, `NPV` *(for pretending you understand amortization)*
- **Info:** `ISBLANK`, `ISNUMBER`, `ISTEXT`, `ISERROR`, `ISNA`, `ISLOGICAL`

### 14 Editable Templates (Because Starting From A1 Is Scary)
Open the **Templates** gallery at the bottom of the sidebar. Click any card to spin up a new sheet, click **Edit** to customize its defaults right in the grid (categories, budget amounts, formulas, colors, charts), hit **Save Current Sheet** to immortalize your own masterpiece, or click **Restore Defaults** when you inevitably break everything.

| Category | Templates |
| --- | --- |
| **Finance** | **Monthly Budget**, **Biweekly Budget** *(2-paycheck summary)*, **Savings Plan**, **Investment Monitoring**, **Debt Payoff**, **Net Worth**, **Subscriptions**, **Checkbook Register** |
| **Work** | **Freelance Invoice**, **Project Tracker** |
| **Personal** | **Recipes** *(live servings scaler!)*, **Trip Planner** *(Lisbon in April)*, **Habit Tracker** *(7-day grid)*, **Fitness & Macros** |

### Live GPU-Rendered Charts
Click the bar chart icon in the toolbar (or **`•••` → Add Chart from Selection**). Charts pull directly from evaluated formula values—change a cell, watch the chart react in real time. Click the chart type pill to cycle through:

- **Donut** — Smooth vector ring chart with hollow total and percentage legend.
- **Grouped** — Side-by-side Budget vs. Actual bars around a true `$0.00` axis (negatives go *down*, like your bank balance after rent day).
- **Bar** — Classic vertical rounded bars.
- **H-Bar** — Horizontal progress-style bars.
- **Line** — Dot-and-stem trend view (great for watching your checking balance survive payday).
- **Share** — Proportional multi-color breakdown bar with % legend.

### QFX / OFX Bank Import
A pure-Rust parser for both OFX 1.x SGML (the unclosed-tag fever dream banks still ship in 2026) and OFX 2.x XML.
- Use **`•••` → Import QFX / OFX…** or **`Templates` → Import QFX / OFX…**.
- Auto-sorts chronologically, decodes HTML entities (`Trader Joe&apos;s` → `Trader Joe's`), auto-guesses categories (`Groceries`, `Housing`, `Utilities`, `Dining`, `Income`, `Transfer`), skips duplicates on re-import, and wires live running balance formulas (`=H{prev}-F{row}+G{row}`).

### Folders & Smart Folders
Organize sheets like Apple Notes:
- Click the **New Folder** icon right in front of the compose icon in the sidebar header.
- Toggle **Make into Smart Folder** to dynamically collect sheets matching a keyword, tag, or cell value.
- Move sheets between folders from the **`•••`** menu. Deleting a folder safely leaves your sheets in **All Sheets** (no accidental data tragedies).

### Keyboard Shortcuts
| Shortcut | Action |
| --- | --- |
| `Arrow` / `Shift+Arrow` | Move / extend selection |
| `Tab` / `Shift+Tab` | Move right / left |
| `Enter` | Edit active cell |
| Type any character | Start typing right into the cell |
| `Backspace` / `Delete` | Clear selected cells |
| `⌘B` / `Ctrl+B` | Bold |
| `⌘I` / `Ctrl+I` | Italic |
| `⌘C` / `Ctrl+C` · `⌘V` / `Ctrl+V` | Copy / Paste *(shifts relative formula refs!)* |
| `⌘Z` / `Ctrl+Z` | Undo |
| `⌘⇧Z` / `Ctrl+Shift+Z` / `Ctrl+Y` | Redo |
| `⌘N` / `Ctrl+N` | New Sheet |
| `Esc` | Dismiss modal or popover |

---

## Build & Run

Requires Rust (`1.99+`).

```sh
cargo test
cargo run --release
```

All your sheets, folders, charts, and customized templates auto-save to:

- **Windows:** `%APPDATA%\NotesSheets\workbook.json`
- **macOS:** `~/Library/Application Support/NotesSheets/workbook.json`
- **Linux:** `$XDG_DATA_HOME/NotesSheets/workbook.json` (or `~/.local/share/NotesSheets/workbook.json`)

On Windows, the release build runs without a console window, embeds `assets/AppIcon.ico` via `build.rs` + `assets/app.rc` (using the Windows SDK's `rc.exe`), exports CSVs to `%USERPROFILE%\Downloads`, and opens the native Windows file picker for QFX / OFX imports.

*(One tidy JSON file. Easy to back up. Slightly terrifying to open when you see how much you spent on coffee.)*

## Headless Mode (For Robots & Perfectionists)

Because Rune runs completely headless, you can render pixel-perfect PNG snapshots without even opening a window:

```sh
./target/debug/notes-sheets --snap lisbon.png --scene lisbon --size 1080x700 --scale 2 --settle
```

Available scenes: `lisbon`, `budget`, `biweekly`, `checkbook`, `charts`, `formula`, `range`, `new-folder`, `templates`, `template-edit`.

---

## License

Built with Rust, Rune, caffeine, and strong opinions about hairline grid borders.
