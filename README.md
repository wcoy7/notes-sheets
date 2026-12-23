# Notes Sheets

An Apple Notes–inspired native spreadsheet app built in Rust with [Rune](https://github.com/anomalyco/rune).

## Features

- **Minimal native UI** — Collapsible sidebar, search, folders & smart folders, editable title, sleek formula bar, and sage-green styling.
- **Full formula engine** — 50+ functions (`SUM`, `AVERAGE`, `IF`, `SUMIF`, `COUNTIF`, `VLOOKUP`, `XLOOKUP`, `INDEX`/`MATCH`, `ROUND`, `PMT`, text helpers, etc.), cycle detection (`#CYCLE!`), and reference shifting.
- **Editable Templates (14 built-in)** — Including Monthly Budget, Biweekly Budget, Savings Plan, Investment Monitoring, Checkbook Register, Recipes, Trip Planner, Debt Payoff, Net Worth, Subscriptions, Freelance Invoice, Habit Tracker, Project Tracker, and Fitness & Macros. Customize defaults right in the grid, save any sheet as a template, or restore defaults.
- **Live Native Charts** — GPU-rendered `Donut`, positive/negative `Grouped` bar, `Bar`, `H-Bar`, `Line`, and proportional `Share` charts updated directly from evaluated formulas.
- **QFX / OFX Import** — Pure-Rust SGML/XML parser to import bank statements directly into a Checkbook Register with running balance formulas and duplicate detection.
- **Auto-persistence** — Saves to `~/Library/Application Support/NotesSheets/workbook.json` and supports CSV export.

## Build & Run

```sh
cargo test
cargo run --release
```

## Headless Snapshots

```sh
./target/debug/notes-sheets --snap lisbon.png --scene lisbon --size 1080x700 --scale 2 --settle
```
