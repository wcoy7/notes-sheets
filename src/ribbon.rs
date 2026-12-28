use crate::icons;
use crate::state::RibbonTab;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeSkin {
    #[default]
    Sage,
    Blue,
    Slate,
    Plum,
    Dark,
    /// Follows the live Omarchy desktop theme (`omarchy theme set …`).
    Omarchy,
}

impl ThemeSkin {
    pub const ALL: &'static [ThemeSkin] = &[
        ThemeSkin::Sage,
        ThemeSkin::Blue,
        ThemeSkin::Slate,
        ThemeSkin::Plum,
        ThemeSkin::Dark,
        ThemeSkin::Omarchy,
    ];

    /// Skins offered on this machine: `Omarchy` only shows up on an Omarchy desktop.
    pub fn available() -> Vec<ThemeSkin> {
        let omarchy = crate::platform::omarchy_present();
        Self::ALL
            .iter()
            .copied()
            .filter(|s| *s != ThemeSkin::Omarchy || omarchy)
            .collect()
    }

    /// First-run skin: follow the desktop on Omarchy, Sage everywhere else.
    pub fn platform_default() -> ThemeSkin {
        if crate::platform::omarchy_present() { ThemeSkin::Omarchy } else { ThemeSkin::Sage }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ThemeSkin::Sage => "Sage",
            ThemeSkin::Blue => "Blue",
            ThemeSkin::Slate => "Slate",
            ThemeSkin::Plum => "Plum",
            ThemeSkin::Dark => "Dark",
            ThemeSkin::Omarchy => "Omarchy",
        }
    }

    pub fn swatch(&self) -> u32 {
        match self {
            ThemeSkin::Sage => 0x2E7D4F,
            ThemeSkin::Blue => 0x1F5F99,
            ThemeSkin::Slate => 0x3B4D5E,
            ThemeSkin::Plum => 0x6E3A6D,
            ThemeSkin::Dark => 0x1E2120,
            ThemeSkin::Omarchy => crate::platform::omarchy_palette().map_or(0x7AA2F7, |p| p.accent),
        }
    }

    pub fn next(&self) -> ThemeSkin {
        let skins = Self::available();
        let i = skins.iter().position(|s| s == self).unwrap_or(0);
        skins[(i + 1) % skins.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CommandCategory {
    #[default]
    Popular,
    All,
    Formatting,
    Cells,
    Formulas,
    Charts,
    Data,
    File,
}

impl CommandCategory {
    pub const ALL: &'static [CommandCategory] = &[
        CommandCategory::Popular,
        CommandCategory::All,
        CommandCategory::Formatting,
        CommandCategory::Cells,
        CommandCategory::Formulas,
        CommandCategory::Data,
        CommandCategory::Charts,
        CommandCategory::File,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            CommandCategory::Popular => "Popular Commands",
            CommandCategory::All => "All Commands",
            CommandCategory::Formatting => "Formatting & Styles",
            CommandCategory::Cells => "Cells & Editing",
            CommandCategory::Formulas => "Formulas",
            CommandCategory::Data => "Data Tools",
            CommandCategory::Charts => "Charts & View",
            CommandCategory::File => "File & Sync",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandId {
    // Workbook & File
    Save,
    Undo,
    Redo,
    NewSheet,
    DuplicateSheet,
    DeleteSheet,
    Templates,
    SaveAsTemplate,
    ImportQfx,
    ExportCsv,
    NewFolder,
    SyncMenu,
    SyncNow,
    ShowSyncFolder,
    // Clipboard & Edit
    Paste,
    Cut,
    Copy,
    ClearCell,
    ClearFormatting,
    // Font & Format
    FormatMenu,
    Bold,
    Italic,
    TextColor,
    FillColor,
    FormatCurrency,
    FormatPercent,
    FormatNumber,
    FormatAuto,
    // Alignment
    AlignTop,
    AlignMiddle,
    AlignBottom,
    AlignLeft,
    AlignCenter,
    AlignRight,
    // Cells
    InsertRow,
    DeleteRow,
    InsertCol,
    DeleteCol,
    // Styles
    StyleHeader,
    StyleTotal,
    StyleHighlight,
    StyleNote,
    // Formulas
    AutoSum,
    FnAverage,
    FnCount,
    FnMax,
    FnIf,
    FnCountIf,
    FnSumIf,
    FnVlookup,
    FnToday,
    FnDays,
    FunctionsMenu,
    // Data tab commands
    ImportCsv,
    RefreshAll,
    SortAsc,
    SortDesc,
    ToggleFilter,
    ClearFilter,
    ReapplyFilter,
    RemoveDuplicates,
    TextToColumns,
    TrimSpaces,
    FillDown,
    DataValidation,
    SubtotalRow,
    FreezeHeader,
    FreezeFirstCol,
    ColumnStats,
    GroupRows,
    AutoFitCol,
    AutoFitAllCols,
    MoveColLeft,
    MoveColRight,
    ZebraStriping,
    CycleGridLines,
    CopyWithHeaders,
    // DevExpress Grid + Excel Page Scaling
    FindPanel,
    CondFormatMenu,
    ToggleSummaryFooter,
    ColumnChooser,
    PageSetupMenu,
    PrintPreview,
    TogglePageBreaks,
    SetPrintArea,
    ClearPrintArea,
    ExportPrintHtml,
    OpenReportWriter,
    ImportCrystalRpt,
    ExportReportHtml,
    // Charts & View
    AddChart,
    ToggleCharts,
    ToggleSidebar,
    RibbonFull,
    RibbonIcons,
    RibbonHidden,
    ZoomOut,
    ZoomReset,
    ZoomIn,
    MoreMenu,
    CustomizeRibbon,
    CommandPalette,
    ToggleRadialMenu,
    ToggleKeyTips,
    OpenBackstage,
    CheckUpdates,
    About,
    BackupBinder,
    RestoreBinder,
    SpellCheck,
    OnlineTemplates,
    AiInstallSkill,
    ExportPdf,
    CycleTheme,
    ThemeSage,
    ThemeBlue,
    ThemeSlate,
    ThemePlum,
    ThemeDark,
}

impl CommandId {
    pub const ALL: &'static [CommandId] = &[
        CommandId::Save,
        CommandId::Undo,
        CommandId::Redo,
        CommandId::Paste,
        CommandId::Cut,
        CommandId::Copy,
        CommandId::ClearFormatting,
        CommandId::ClearCell,
        CommandId::FormatMenu,
        CommandId::Bold,
        CommandId::Italic,
        CommandId::TextColor,
        CommandId::FillColor,
        CommandId::FormatCurrency,
        CommandId::FormatPercent,
        CommandId::FormatNumber,
        CommandId::FormatAuto,
        CommandId::AlignTop,
        CommandId::AlignMiddle,
        CommandId::AlignBottom,
        CommandId::AlignLeft,
        CommandId::AlignCenter,
        CommandId::AlignRight,
        CommandId::InsertRow,
        CommandId::DeleteRow,
        CommandId::InsertCol,
        CommandId::DeleteCol,
        CommandId::StyleHeader,
        CommandId::StyleTotal,
        CommandId::StyleHighlight,
        CommandId::StyleNote,
        CommandId::AutoSum,
        CommandId::FnAverage,
        CommandId::FnCount,
        CommandId::FnMax,
        CommandId::FnIf,
        CommandId::FnCountIf,
        CommandId::FnSumIf,
        CommandId::FnVlookup,
        CommandId::FnToday,
        CommandId::FnDays,
        CommandId::FunctionsMenu,
        CommandId::ImportCsv,
        CommandId::RefreshAll,
        CommandId::SortAsc,
        CommandId::SortDesc,
        CommandId::ToggleFilter,
        CommandId::ClearFilter,
        CommandId::ReapplyFilter,
        CommandId::RemoveDuplicates,
        CommandId::TextToColumns,
        CommandId::TrimSpaces,
        CommandId::FillDown,
        CommandId::DataValidation,
        CommandId::SubtotalRow,
        CommandId::FreezeHeader,
        CommandId::FreezeFirstCol,
        CommandId::ColumnStats,
        CommandId::GroupRows,
        CommandId::AutoFitCol,
        CommandId::AutoFitAllCols,
        CommandId::MoveColLeft,
        CommandId::MoveColRight,
        CommandId::ZebraStriping,
        CommandId::CycleGridLines,
        CommandId::CopyWithHeaders,
        CommandId::FindPanel,
        CommandId::CondFormatMenu,
        CommandId::ToggleSummaryFooter,
        CommandId::ColumnChooser,
        CommandId::PageSetupMenu,
        CommandId::PrintPreview,
        CommandId::TogglePageBreaks,
        CommandId::SetPrintArea,
        CommandId::ClearPrintArea,
        CommandId::ExportPrintHtml,
        CommandId::OpenReportWriter,
        CommandId::ImportCrystalRpt,
        CommandId::ExportReportHtml,
        CommandId::AddChart,
        CommandId::ToggleCharts,
        CommandId::NewSheet,
        CommandId::DuplicateSheet,
        CommandId::DeleteSheet,
        CommandId::Templates,
        CommandId::SaveAsTemplate,
        CommandId::NewFolder,
        CommandId::ImportQfx,
        CommandId::ExportCsv,
        CommandId::SyncMenu,
        CommandId::SyncNow,
        CommandId::ShowSyncFolder,
        CommandId::ToggleSidebar,
        CommandId::RibbonFull,
        CommandId::RibbonIcons,
        CommandId::RibbonHidden,
        CommandId::ZoomOut,
        CommandId::ZoomReset,
        CommandId::ZoomIn,
        CommandId::MoreMenu,
        CommandId::CustomizeRibbon,
        CommandId::CommandPalette,
        CommandId::ToggleRadialMenu,
        CommandId::ToggleKeyTips,
        CommandId::OpenBackstage,
        CommandId::CheckUpdates,
        CommandId::About,
        CommandId::BackupBinder,
        CommandId::RestoreBinder,
        CommandId::SpellCheck,
        CommandId::OnlineTemplates,
        CommandId::AiInstallSkill,
        CommandId::ExportPdf,
        CommandId::CycleTheme,
        CommandId::ThemeSage,
        CommandId::ThemeBlue,
        CommandId::ThemeSlate,
        CommandId::ThemePlum,
        CommandId::ThemeDark,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            CommandId::Save => "Save",
            CommandId::Undo => "Undo",
            CommandId::Redo => "Redo",
            CommandId::NewSheet => "New Sheet",
            CommandId::DuplicateSheet => "Duplicate Sheet",
            CommandId::DeleteSheet => "Delete Sheet",
            CommandId::Templates => "Templates Gallery",
            CommandId::SaveAsTemplate => "Save as Template",
            CommandId::ImportQfx => "Import QFX / OFX",
            CommandId::ExportCsv => "Export CSV",
            CommandId::NewFolder => "New Folder",
            CommandId::SyncMenu => "Cloud Sync",
            CommandId::SyncNow => "Sync Now",
            CommandId::ShowSyncFolder => "Show Sync Folder",
            CommandId::Paste => "Paste",
            CommandId::Cut => "Cut",
            CommandId::Copy => "Copy",
            CommandId::ClearCell => "Clear Cell",
            CommandId::ClearFormatting => "Clear Formatting",
            CommandId::FormatMenu => "Number Format",
            CommandId::Bold => "Bold",
            CommandId::Italic => "Italic",
            CommandId::TextColor => "Font Color",
            CommandId::FillColor => "Fill Color",
            CommandId::FormatCurrency => "Currency ($)",
            CommandId::FormatPercent => "Percent (%)",
            CommandId::FormatNumber => "Number (#)",
            CommandId::FormatAuto => "Automatic Format",
            CommandId::AlignTop => "Top Align",
            CommandId::AlignMiddle => "Middle Align",
            CommandId::AlignBottom => "Bottom Align",
            CommandId::AlignLeft => "Align Left",
            CommandId::AlignCenter => "Center",
            CommandId::AlignRight => "Align Right",
            CommandId::InsertRow => "Insert Row",
            CommandId::DeleteRow => "Delete Row",
            CommandId::InsertCol => "Insert Column",
            CommandId::DeleteCol => "Delete Column",
            CommandId::StyleHeader => "Style: Header",
            CommandId::StyleTotal => "Style: Total",
            CommandId::StyleHighlight => "Style: Highlight",
            CommandId::StyleNote => "Style: Note",
            CommandId::AutoSum => "AutoSum",
            CommandId::FnAverage => "Average Formula",
            CommandId::FnCount => "Count Formula",
            CommandId::FnMax => "Max Formula",
            CommandId::FnIf => "IF Formula",
            CommandId::FnCountIf => "COUNTIF Formula",
            CommandId::FnSumIf => "SUMIF Formula",
            CommandId::FnVlookup => "VLOOKUP Formula",
            CommandId::FnToday => "TODAY() Formula",
            CommandId::FnDays => "DAYS() Formula",
            CommandId::FunctionsMenu => "All Formulas",
            CommandId::ImportCsv => "Import CSV",
            CommandId::RefreshAll => "Refresh All",
            CommandId::SortAsc => "Sort A to Z",
            CommandId::SortDesc => "Sort Z to A",
            CommandId::ToggleFilter => "Filter",
            CommandId::ClearFilter => "Clear Filter",
            CommandId::ReapplyFilter => "Reapply Filter",
            CommandId::RemoveDuplicates => "Remove Duplicates",
            CommandId::TextToColumns => "Text to Columns",
            CommandId::TrimSpaces => "Trim Spaces",
            CommandId::FillDown => "Fill Down",
            CommandId::DataValidation => "Data Validation",
            CommandId::SubtotalRow => "Subtotal Row",
            CommandId::FreezeHeader => "Freeze Header",
            CommandId::FreezeFirstCol => "Freeze First Column",
            CommandId::ColumnStats => "Column Stats",
            CommandId::GroupRows => "Group Rows By…",
            CommandId::AutoFitCol => "Auto-Fit Column",
            CommandId::AutoFitAllCols => "Auto-Fit All Columns",
            CommandId::MoveColLeft => "Move Column Left",
            CommandId::MoveColRight => "Move Column Right",
            CommandId::ZebraStriping => "Alternating Rows",
            CommandId::CycleGridLines => "Grid Lines Mode",
            CommandId::CopyWithHeaders => "Copy with Headers",
            CommandId::FindPanel => "Find in Sheet",
            CommandId::CondFormatMenu => "Conditional Formatting",
            CommandId::ToggleSummaryFooter => "Summary Footer Row",
            CommandId::ColumnChooser => "Column Chooser",
            CommandId::PageSetupMenu => "Page Setup & Scaling",
            CommandId::PrintPreview => "Print Preview",
            CommandId::TogglePageBreaks => "Show Page Breaks",
            CommandId::SetPrintArea => "Set Print Area",
            CommandId::ClearPrintArea => "Clear Print Area",
            CommandId::ExportPrintHtml => "Export Printable HTML",
            CommandId::OpenReportWriter => "Report Writer",
            CommandId::ImportCrystalRpt => "Import Crystal Report (.rpt)",
            CommandId::ExportReportHtml => "Export Report HTML",
            CommandId::AddChart => "Add Chart",
            CommandId::ToggleCharts => "Show / Hide Charts",
            CommandId::ToggleSidebar => "Toggle Sidebar",
            CommandId::RibbonFull => "Ribbon: Full",
            CommandId::RibbonIcons => "Ribbon: Icons Only",
            CommandId::RibbonHidden => "Ribbon: Hidden",
            CommandId::ZoomOut => "Zoom Out",
            CommandId::ZoomReset => "Zoom 100%",
            CommandId::ZoomIn => "Zoom In",
            CommandId::MoreMenu => "More Actions",
            CommandId::CustomizeRibbon => "Customize Ribbon",
            CommandId::CommandPalette => "Command Search",
            CommandId::ToggleRadialMenu => "Radial Quick Menu",
            CommandId::ToggleKeyTips => "Toggle KeyTips",
            CommandId::OpenBackstage => "File Backstage View",
            CommandId::CheckUpdates => "Check for Updates",
            CommandId::About => "About Omabinder",
            CommandId::BackupBinder => "Backup Binder…",
            CommandId::RestoreBinder => "Restore Binder…",
            CommandId::SpellCheck => "Spell Check",
            CommandId::OnlineTemplates => "Online Templates",
            CommandId::AiInstallSkill => "Install AI Skill",
            CommandId::ExportPdf => "Export PDF",
            CommandId::CycleTheme => "Cycle Theme Skin",
            CommandId::ThemeSage => "Theme: Sage",
            CommandId::ThemeBlue => "Theme: Classic Blue",
            CommandId::ThemeSlate => "Theme: Slate",
            CommandId::ThemePlum => "Theme: Plum",
            CommandId::ThemeDark => "Theme: Dark Mode",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            CommandId::Save => "Save workbook and notify folder sync",
            CommandId::Undo => "Undo the last edit",
            CommandId::Redo => "Redo the previously undone edit",
            CommandId::NewSheet => "Create a blank sheet",
            CommandId::DuplicateSheet => "Make a copy of the active sheet",
            CommandId::DeleteSheet => "Remove the active sheet",
            CommandId::Templates => "Browse and edit built-in templates",
            CommandId::SaveAsTemplate => "Save this sheet as a reusable template",
            CommandId::ImportQfx => "Import QFX or OFX bank statements",
            CommandId::ImportCsv => "Import quoted RFC-4180 CSV data",
            CommandId::ExportCsv => "Export the active sheet to Downloads CSV",
            CommandId::NewFolder => "Create a folder or smart folder",
            CommandId::SyncMenu => "Choose a cloud sync folder",
            CommandId::SyncNow => "Run an immediate sync check",
            CommandId::ShowSyncFolder => "Open the active sync folder",
            CommandId::Paste => "Paste range TSV or formula with shifted refs",
            CommandId::Cut => "Copy selection and clear cells",
            CommandId::Copy => "Copy selection to the system clipboard",
            CommandId::CopyWithHeaders => "Copy selection with row 1 headers",
            CommandId::ClearCell => "Clear raw values from selected cells",
            CommandId::ClearFormatting => "Reset styles on selected cells",
            CommandId::FormatMenu => "Choose Excel-style data type or format",
            CommandId::Bold => "Toggle bold text formatting",
            CommandId::Italic => "Toggle italic text formatting",
            CommandId::TextColor => "Set cell text color",
            CommandId::FillColor => "Set cell background fill color",
            CommandId::FormatCurrency => "Format selection as Currency ($1,234.56)",
            CommandId::FormatPercent => "Format selection as Percent (12.3%)",
            CommandId::FormatNumber => "Format selection as Number (1,234.56)",
            CommandId::FormatAuto => "Use automatic value formatting",
            CommandId::AlignTop => "Align cell content to the top",
            CommandId::AlignMiddle => "Center cell content vertically",
            CommandId::AlignBottom => "Align cell content to the bottom",
            CommandId::AlignLeft => "Align cell content left",
            CommandId::AlignCenter => "Center cell content horizontally",
            CommandId::AlignRight => "Align cell content right",
            CommandId::InsertRow => "Insert a row above the active cell",
            CommandId::DeleteRow => "Delete the active row",
            CommandId::InsertCol => "Insert a column left of the active cell",
            CommandId::DeleteCol => "Delete the active column",
            CommandId::StyleHeader => "Apply header preset style",
            CommandId::StyleTotal => "Apply total summary preset style",
            CommandId::StyleHighlight => "Apply amber highlight preset style",
            CommandId::StyleNote => "Apply soft blue note preset style",
            CommandId::AutoSum => "Insert a =SUM(...) formula",
            CommandId::FnAverage => "Insert an =AVERAGE(...) formula",
            CommandId::FnCount => "Insert a =COUNT(...) formula",
            CommandId::FnMax => "Insert a =MAX(...) formula",
            CommandId::FnIf => "Insert an =IF(...) formula",
            CommandId::FnCountIf => "Insert a =COUNTIF(...) formula",
            CommandId::FnSumIf => "Insert a =SUMIF(...) formula",
            CommandId::FnVlookup => "Insert a =VLOOKUP(...) formula",
            CommandId::FnToday => "Insert today's date formula",
            CommandId::FnDays => "Calculate days between two dates",
            CommandId::FunctionsMenu => "Open the formula snippet library",
            CommandId::RefreshAll => "Recalculate all sheets and trigger sync",
            CommandId::SortAsc => "Sort column ascending (keeps header pinned)",
            CommandId::SortDesc => "Sort column descending (keeps header pinned)",
            CommandId::ToggleFilter => "Show or hide Excel-style header AutoFilter",
            CommandId::ClearFilter => "Clear all active column filters",
            CommandId::ReapplyFilter => "Reapply active AutoFilter rules",
            CommandId::RemoveDuplicates => "Remove duplicate data rows",
            CommandId::TextToColumns => "Split delimited text into adjacent columns",
            CommandId::TrimSpaces => "Trim leading/trailing and extra spaces",
            CommandId::FillDown => "Copy top row downward with shifted formulas",
            CommandId::DataValidation => "Highlight cells violating column rules",
            CommandId::SubtotalRow => "Append a live =SUM(...) total row",
            CommandId::GroupRows => "Group rows with collapsible headers and sums",
            CommandId::FreezeHeader => "Pin row 1 above scrolling rows",
            CommandId::FreezeFirstCol => "Pin column A divider",
            CommandId::ColumnStats => "Show Count, Sum, Avg, Min, Max",
            CommandId::AutoFitCol => "Resize active column to fit content",
            CommandId::AutoFitAllCols => "Resize all columns to fit content",
            CommandId::MoveColLeft => "Swap column left and remap formulas",
            CommandId::MoveColRight => "Swap column right and remap formulas",
            CommandId::ZebraStriping => "Toggle alternating row background tint",
            CommandId::CycleGridLines => "Cycle Both / Horizontal / Vertical / None",
            CommandId::FindPanel => "Open in-grid search bar (supports AND, OR, quotes, col:value)",
            CommandId::CondFormatMenu => "Add Data Bars, Color Scales, Icon Sets, and highlight rules",
            CommandId::ToggleSummaryFooter => "Pin live totals & aggregate row at the bottom of the grid",
            CommandId::ColumnChooser => "Show or hide individual columns",
            CommandId::PageSetupMenu => "Set Excel-style page scaling (1 Page, 1×X, X×Y, or %)",
            CommandId::PrintPreview => "Preview scaled pages before printing or exporting",
            CommandId::TogglePageBreaks => "Show dashed page break lines on the grid",
            CommandId::SetPrintArea => "Restrict printing and Print Preview to the selected range",
            CommandId::ClearPrintArea => "Clear the custom print area and print the whole sheet",
            CommandId::ExportPrintHtml => "Save a self-contained printable HTML document",
            CommandId::OpenReportWriter => "Open Crystal/DevExpress-inspired banded Report Writer (Design + Preview)",
            CommandId::ImportCrystalRpt => "Best-effort import of an OLE2 Crystal Reports (.rpt) file into a report layout",
            CommandId::ExportReportHtml => "Export the active report to printable HTML with SVG/bar charts",
            CommandId::AddChart => "Create a live chart from selection",
            CommandId::ToggleCharts => "Show or hide the charts panel",
            CommandId::ToggleSidebar => "Show or hide the sheets sidebar",
            CommandId::RibbonFull => "Show tabbed full ribbon",
            CommandId::RibbonIcons => "Show compact single-row icon strip",
            CommandId::RibbonHidden => "Hide ribbon for maximum grid space",
            CommandId::ZoomOut => "Decrease grid zoom by 10%",
            CommandId::ZoomReset => "Reset grid zoom to 100%",
            CommandId::ZoomIn => "Increase grid zoom by 10%",
            CommandId::MoreMenu => "Open more sheet actions",
            CommandId::CustomizeRibbon => "Customize tabs, groups, and QAT buttons",
            CommandId::CommandPalette => "Search and run any command instantly",
            CommandId::ToggleRadialMenu => "Open the circular radial quick menu",
            CommandId::ToggleKeyTips => "Show keyboard KeyTip badges on the ribbon",
            CommandId::OpenBackstage => "Open the full-pane File Backstage view",
            CommandId::CheckUpdates => "Check GitHub Releases for a newer version of Omabinder",
            CommandId::About => "Show Omabinder version, counts, and license",
            CommandId::BackupBinder => "Export your entire binder (all notes, sheets, slides, cards, and folders) to JSON",
            CommandId::RestoreBinder => "Restore your binder from a backup JSON file",
            CommandId::SpellCheck => "Check spelling in the active note, slide deck, flash cards, or sheet",
            CommandId::OnlineTemplates => "Browse and install community templates from GitHub",
            CommandId::AiInstallSkill => "Install the bundled Omabinder SKILL.md into ~/.agents/skills/omabinder/",
            CommandId::ExportPdf => "Export the active note, sheet, deck, cards, kanban, or UDM to a PDF file",
            CommandId::CycleTheme => "Switch to the next app color skin",
            CommandId::ThemeSage => "Apply the default Sage green skin",
            CommandId::ThemeBlue => "Apply the classic Office Blue skin",
            CommandId::ThemeSlate => "Apply the calm Slate gray skin",
            CommandId::ThemePlum => "Apply the rich Plum skin",
            CommandId::ThemeDark => "Apply the modern Dark Mode skin",
        }
    }

    pub fn shortcut(&self) -> Option<&'static str> {
        match self {
            CommandId::Save => Some("Ctrl+S"),
            CommandId::Undo => Some("Ctrl+Z"),
            CommandId::Redo => Some("Ctrl+Y"),
            CommandId::NewSheet => Some("Ctrl+N"),
            CommandId::Bold => Some("Ctrl+B"),
            CommandId::Italic => Some("Ctrl+I"),
            CommandId::Copy => Some("Ctrl+C"),
            CommandId::CopyWithHeaders => Some("Ctrl+Shift+C"),
            CommandId::Paste => Some("Ctrl+V"),
            CommandId::ClearCell => Some("Del"),
            CommandId::RibbonFull | CommandId::RibbonIcons | CommandId::RibbonHidden => Some("Ctrl+Shift+R"),
            CommandId::CommandPalette => Some("Ctrl+K"),
            CommandId::ToggleRadialMenu => Some("Ctrl+M"),
            CommandId::ToggleKeyTips => Some("Ctrl+/"),
            CommandId::AutoFitCol => Some("Dbl-click hdr"),
            _ => None,
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            CommandId::Save => "Save",
            CommandId::Undo => "Undo",
            CommandId::Redo => "Redo",
            CommandId::NewSheet => "New Sheet",
            CommandId::DuplicateSheet => "Duplicate",
            CommandId::DeleteSheet => "Delete",
            CommandId::Templates => "Templates",
            CommandId::SaveAsTemplate => "Save Tpl",
            CommandId::ImportQfx => "Import QFX",
            CommandId::ExportCsv => "Export CSV",
            CommandId::NewFolder => "New Folder",
            CommandId::SyncMenu => "Sync",
            CommandId::SyncNow => "Sync Now",
            CommandId::ShowSyncFolder => "Show Dir",
            CommandId::Paste => "Paste",
            CommandId::Cut => "Cut",
            CommandId::Copy => "Copy",
            CommandId::ClearCell => "Clear Cell",
            CommandId::ClearFormatting => "Clear Fmt",
            CommandId::FormatMenu => "Format",
            CommandId::Bold => "Bold",
            CommandId::Italic => "Italic",
            CommandId::TextColor => "Text Color",
            CommandId::FillColor => "Fill",
            CommandId::FormatCurrency => "$",
            CommandId::FormatPercent => "%",
            CommandId::FormatNumber => "#",
            CommandId::FormatAuto => "Auto",
            CommandId::AlignTop => "Top",
            CommandId::AlignMiddle => "Middle",
            CommandId::AlignBottom => "Bottom",
            CommandId::AlignLeft => "Left",
            CommandId::AlignCenter => "Center",
            CommandId::AlignRight => "Right",
            CommandId::InsertRow => "+ Row",
            CommandId::DeleteRow => "− Row",
            CommandId::InsertCol => "+ Col",
            CommandId::DeleteCol => "− Col",
            CommandId::StyleHeader => "Header",
            CommandId::StyleTotal => "Total",
            CommandId::StyleHighlight => "Highlight",
            CommandId::StyleNote => "Note",
            CommandId::AutoSum => "AutoSum",
            CommandId::FnAverage => "AVERAGE",
            CommandId::FnCount => "COUNT",
            CommandId::FnMax => "MAX",
            CommandId::FnIf => "IF",
            CommandId::FnCountIf => "COUNTIF",
            CommandId::FnSumIf => "SUMIF",
            CommandId::FnVlookup => "VLOOKUP",
            CommandId::FnToday => "TODAY()",
            CommandId::FnDays => "DAYS()",
            CommandId::FunctionsMenu => "Formulas",
            CommandId::ImportCsv => "Import CSV",
            CommandId::RefreshAll => "Refresh All",
            CommandId::SortAsc => "Sort A–Z",
            CommandId::SortDesc => "Sort Z–A",
            CommandId::ToggleFilter => "Filter",
            CommandId::ClearFilter => "Clear",
            CommandId::ReapplyFilter => "Reapply",
            CommandId::RemoveDuplicates => "Dedupe",
            CommandId::TextToColumns => "Split Cols",
            CommandId::TrimSpaces => "Trim",
            CommandId::FillDown => "Fill Down",
            CommandId::DataValidation => "Validation",
            CommandId::SubtotalRow => "Subtotal",
            CommandId::FreezeHeader => "Freeze",
            CommandId::FreezeFirstCol => "Freeze Col",
            CommandId::ColumnStats => "Stats",
            CommandId::GroupRows => "Group",
            CommandId::AutoFitCol => "Auto-Fit",
            CommandId::AutoFitAllCols => "Fit All",
            CommandId::MoveColLeft => "Col ←",
            CommandId::MoveColRight => "Col →",
            CommandId::ZebraStriping => "Zebra",
            CommandId::CycleGridLines => "Grid Lines",
            CommandId::CopyWithHeaders => "Copy w/ Hdr",
            CommandId::FindPanel => "Find",
            CommandId::CondFormatMenu => "Cond. Fmt",
            CommandId::ToggleSummaryFooter => "Totals",
            CommandId::ColumnChooser => "Columns",
            CommandId::PageSetupMenu => "Page Setup",
            CommandId::PrintPreview => "Preview",
            CommandId::TogglePageBreaks => "Breaks",
            CommandId::SetPrintArea => "Set Area",
            CommandId::ClearPrintArea => "Clear Area",
            CommandId::ExportPrintHtml => "Print HTML",
            CommandId::OpenReportWriter => "Reports",
            CommandId::ImportCrystalRpt => "Import .rpt",
            CommandId::ExportReportHtml => "Export Rpt",
            CommandId::AddChart => "Add Chart",
            CommandId::ToggleCharts => "Charts",
            CommandId::ToggleSidebar => "Sidebar",
            CommandId::RibbonFull => "Full",
            CommandId::RibbonIcons => "Icons",
            CommandId::RibbonHidden => "Hide",
            CommandId::ZoomOut => "Zoom −",
            CommandId::ZoomReset => "100%",
            CommandId::ZoomIn => "Zoom +",
            CommandId::MoreMenu => "More",
            CommandId::CustomizeRibbon => "Customize",
            CommandId::CommandPalette => "Search",
            CommandId::ToggleRadialMenu => "Radial",
            CommandId::ToggleKeyTips => "KeyTips",
            CommandId::OpenBackstage => "Backstage",
            CommandId::CheckUpdates => "Updates",
            CommandId::About => "About",
            CommandId::BackupBinder => "Backup",
            CommandId::RestoreBinder => "Restore",
            CommandId::SpellCheck => "Spell",
            CommandId::OnlineTemplates => "Online Tpls",
            CommandId::AiInstallSkill => "AI Skill",
            CommandId::ExportPdf => "PDF",
            CommandId::CycleTheme => "Theme",
            CommandId::ThemeSage => "Sage",
            CommandId::ThemeBlue => "Blue",
            CommandId::ThemeSlate => "Slate",
            CommandId::ThemePlum => "Plum",
            CommandId::ThemeDark => "Dark",
        }
    }

    pub fn is_popular(&self) -> bool {
        matches!(
            self,
            CommandId::Save
                | CommandId::Undo
                | CommandId::Redo
                | CommandId::Paste
                | CommandId::Cut
                | CommandId::Copy
                | CommandId::Bold
                | CommandId::Italic
                | CommandId::TextColor
                | CommandId::FillColor
                | CommandId::AlignCenter
                | CommandId::FormatCurrency
                | CommandId::FormatPercent
                | CommandId::InsertRow
                | CommandId::DeleteRow
                | CommandId::InsertCol
                | CommandId::DeleteCol
                | CommandId::ClearFormatting
                | CommandId::AutoSum
                | CommandId::AddChart
                | CommandId::NewSheet
                | CommandId::ImportQfx
                | CommandId::ImportCsv
                | CommandId::ExportCsv
                | CommandId::SortAsc
                | CommandId::SortDesc
                | CommandId::ToggleFilter
                | CommandId::RemoveDuplicates
                | CommandId::RefreshAll
                | CommandId::Templates
                | CommandId::SyncNow
        )
    }

    pub fn category(&self) -> CommandCategory {
        match self {
            CommandId::Bold
            | CommandId::Italic
            | CommandId::TextColor
            | CommandId::FillColor
            | CommandId::FormatMenu
            | CommandId::FormatCurrency
            | CommandId::FormatPercent
            | CommandId::FormatNumber
            | CommandId::FormatAuto
            | CommandId::AlignTop
            | CommandId::AlignMiddle
            | CommandId::AlignBottom
            | CommandId::AlignLeft
            | CommandId::AlignCenter
            | CommandId::AlignRight
            | CommandId::StyleHeader
            | CommandId::StyleTotal
            | CommandId::StyleHighlight
            | CommandId::StyleNote
            | CommandId::ClearFormatting => CommandCategory::Formatting,

            CommandId::Paste
            | CommandId::Cut
            | CommandId::Copy
            | CommandId::ClearCell
            | CommandId::InsertRow
            | CommandId::DeleteRow
            | CommandId::InsertCol
            | CommandId::DeleteCol
            | CommandId::Undo
            | CommandId::Redo => CommandCategory::Cells,

            CommandId::AutoSum
            | CommandId::FnAverage
            | CommandId::FnCount
            | CommandId::FnMax
            | CommandId::FnIf
            | CommandId::FnCountIf
            | CommandId::FnSumIf
            | CommandId::FnVlookup
            | CommandId::FnToday
            | CommandId::FnDays
            | CommandId::FunctionsMenu => CommandCategory::Formulas,

            CommandId::ImportCsv
            | CommandId::RefreshAll
            | CommandId::SortAsc
            | CommandId::SortDesc
            | CommandId::ToggleFilter
            | CommandId::ClearFilter
            | CommandId::ReapplyFilter
            | CommandId::RemoveDuplicates
            | CommandId::TextToColumns
            | CommandId::TrimSpaces
            | CommandId::FillDown
            | CommandId::DataValidation
            | CommandId::SubtotalRow
            | CommandId::FreezeHeader
            | CommandId::FreezeFirstCol
            | CommandId::ColumnStats
            | CommandId::GroupRows
            | CommandId::AutoFitCol
            | CommandId::AutoFitAllCols
            | CommandId::MoveColLeft
            | CommandId::MoveColRight
            | CommandId::FindPanel
            | CommandId::CondFormatMenu
            | CommandId::ToggleSummaryFooter
            | CommandId::ColumnChooser
            | CommandId::CopyWithHeaders => CommandCategory::Data,

            CommandId::PageSetupMenu
            | CommandId::PrintPreview
            | CommandId::TogglePageBreaks
            | CommandId::SetPrintArea
            | CommandId::ClearPrintArea
            | CommandId::ExportPrintHtml
            | CommandId::OpenReportWriter
            | CommandId::ImportCrystalRpt
            | CommandId::ExportReportHtml
            | CommandId::AddChart
            | CommandId::ToggleCharts
            | CommandId::ToggleSidebar
            | CommandId::ZebraStriping
            | CommandId::CycleGridLines
            | CommandId::RibbonFull
            | CommandId::RibbonIcons
            | CommandId::RibbonHidden
            | CommandId::ZoomOut
            | CommandId::ZoomReset
            | CommandId::ZoomIn
            | CommandId::MoreMenu
            | CommandId::CustomizeRibbon
            | CommandId::CommandPalette
            | CommandId::ToggleRadialMenu
            | CommandId::ToggleKeyTips
            | CommandId::OpenBackstage
            | CommandId::CheckUpdates
            | CommandId::About
            | CommandId::BackupBinder
            | CommandId::RestoreBinder
            | CommandId::SpellCheck
            | CommandId::OnlineTemplates
            | CommandId::AiInstallSkill
            | CommandId::ExportPdf
            | CommandId::CycleTheme
            | CommandId::ThemeSage
            | CommandId::ThemeBlue
            | CommandId::ThemeSlate
            | CommandId::ThemePlum
            | CommandId::ThemeDark => CommandCategory::Charts,

            CommandId::Save
            | CommandId::NewSheet
            | CommandId::DuplicateSheet
            | CommandId::DeleteSheet
            | CommandId::Templates
            | CommandId::SaveAsTemplate
            | CommandId::NewFolder
            | CommandId::ImportQfx
            | CommandId::ExportCsv
            | CommandId::SyncMenu
            | CommandId::SyncNow
            | CommandId::ShowSyncFolder => CommandCategory::File,
        }
    }

    pub fn matches_filter(&self, cat: CommandCategory, query: &str) -> bool {
        let cat_ok = match cat {
            CommandCategory::Popular => self.is_popular(),
            CommandCategory::All => true,
            other => self.category() == other,
        };
        if !cat_ok {
            return false;
        }
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        self.label().to_lowercase().contains(&q) || self.short_label().to_lowercase().contains(&q)
    }

    pub fn icon(&self) -> &'static rune::Icon {
        match self {
            CommandId::Save | CommandId::SaveAsTemplate => &icons::SAVE,
            CommandId::Undo => &icons::UNDO,
            CommandId::Redo => &icons::REDO,
            CommandId::NewSheet => &icons::COMPOSE,
            CommandId::DuplicateSheet | CommandId::Copy => &icons::COPY,
            CommandId::DeleteSheet => &icons::TRASH,
            CommandId::Templates => &icons::TEMPLATES,
            CommandId::ImportQfx => &icons::UPLOAD,
            CommandId::ExportCsv => &icons::DOWNLOAD,
            CommandId::NewFolder => &icons::FOLDER_PLUS,
            CommandId::SyncMenu => &icons::CLOUD,
            CommandId::SyncNow => &icons::REFRESH,
            CommandId::ShowSyncFolder => &icons::FOLDER,
            CommandId::Paste => &icons::PASTE,
            CommandId::Cut => &icons::CUT,
            CommandId::ClearCell | CommandId::ClearFormatting => &icons::ERASER,
            CommandId::FormatMenu
            | CommandId::FormatCurrency
            | CommandId::FormatPercent
            | CommandId::FormatNumber
            | CommandId::FormatAuto => &icons::HASH,
            CommandId::Bold | CommandId::Italic | CommandId::TextColor => &icons::STYLES,
            CommandId::FillColor => &icons::FILL_BUCKET,
            CommandId::AlignTop => &icons::ALIGN_TOP,
            CommandId::AlignMiddle => &icons::ALIGN_MIDDLE,
            CommandId::AlignBottom => &icons::ALIGN_BOTTOM,
            CommandId::AlignLeft => &icons::ALIGN_LEFT,
            CommandId::AlignCenter => &icons::ALIGN_CENTER,
            CommandId::AlignRight => &icons::ALIGN_RIGHT,
            CommandId::InsertRow => &icons::ROW_INSERT,
            CommandId::DeleteRow => &icons::ROW_DELETE,
            CommandId::InsertCol => &icons::COL_INSERT,
            CommandId::DeleteCol => &icons::COL_DELETE,
            CommandId::StyleHeader
            | CommandId::StyleTotal
            | CommandId::StyleHighlight
            | CommandId::StyleNote => &icons::STYLES,
            CommandId::AutoSum
            | CommandId::FnAverage
            | CommandId::FnCount
            | CommandId::FnMax
            | CommandId::FnIf
            | CommandId::FnCountIf
            | CommandId::FnSumIf
            | CommandId::FnVlookup
            | CommandId::FunctionsMenu => &icons::SIGMA,
            CommandId::FnToday | CommandId::FnDays => &icons::CALENDAR,
            CommandId::ImportCsv => &icons::CSV_FILE,
            CommandId::RefreshAll => &icons::REFRESH,
            CommandId::SortAsc => &icons::SORT_ASC,
            CommandId::SortDesc => &icons::SORT_DESC,
            CommandId::ToggleFilter | CommandId::ReapplyFilter => &icons::FILTER,
            CommandId::ClearFilter => &icons::FILTER_OFF,
            CommandId::RemoveDuplicates => &icons::DEDUPE,
            CommandId::TextToColumns => &icons::SPLIT_COLS,
            CommandId::TrimSpaces => &icons::SPARK_TRIM,
            CommandId::FillDown => &icons::FILL_DOWN,
            CommandId::DataValidation => &icons::SHIELD_CHECK,
            CommandId::SubtotalRow => &icons::SUBTOTAL,
            CommandId::FreezeHeader => &icons::FREEZE_HEADER,
            CommandId::FreezeFirstCol => &icons::FREEZE_COL,
            CommandId::ColumnStats => &icons::BAR_CHART,
            CommandId::GroupRows => &icons::GROUP_ROWS,
            CommandId::AutoFitCol | CommandId::AutoFitAllCols => &icons::AUTOFIT,
            CommandId::MoveColLeft => &icons::CHEVRON_LEFT,
            CommandId::MoveColRight => &icons::CHEVRON_RIGHT,
            CommandId::ZebraStriping => &icons::ZEBRA,
            CommandId::CycleGridLines => &icons::GRID,
            CommandId::CopyWithHeaders => &icons::COPY,
            CommandId::FindPanel => &icons::SEARCH,
            CommandId::CondFormatMenu => &icons::COND_FMT,
            CommandId::ToggleSummaryFooter => &icons::SUMMARY_ROW,
            CommandId::ColumnChooser => &icons::COLUMNS,
            CommandId::PageSetupMenu => &icons::PAGE_SETUP,
            CommandId::PrintPreview => &icons::PRINT,
            CommandId::TogglePageBreaks | CommandId::SetPrintArea | CommandId::ClearPrintArea => &icons::PAGE_SETUP,
            CommandId::OpenReportWriter => &icons::PRINT,
            CommandId::ImportCrystalRpt => &icons::UPLOAD,
            CommandId::ExportPrintHtml | CommandId::ExportReportHtml => &icons::DOWNLOAD,
            CommandId::AddChart => &icons::BAR_CHART,
            CommandId::ToggleCharts => &icons::CHART_UP,
            CommandId::ToggleSidebar => &icons::SIDEBAR,
            CommandId::RibbonFull => &icons::LAYOUT_FULL,
            CommandId::RibbonIcons => &icons::LAYOUT_ICONS,
            CommandId::RibbonHidden => &icons::EYE_OFF,
            CommandId::ZoomOut => &icons::MINUS,
            CommandId::ZoomReset => &icons::GRID,
            CommandId::ZoomIn => &icons::PLUS,
            CommandId::MoreMenu => &icons::MORE_CIRCLE,
            CommandId::CustomizeRibbon => &icons::RIBBON_MODE,
            CommandId::CommandPalette => &icons::SEARCH,
            CommandId::ToggleRadialMenu => &icons::RADIAL,
            CommandId::ToggleKeyTips => &icons::KEYBOARD,
            CommandId::OpenBackstage => &icons::ALL_SHEETS,
            CommandId::CheckUpdates => &icons::REFRESH,
            CommandId::About => &icons::HELP_CIRCLE,
            CommandId::BackupBinder => &icons::SAVE,
            CommandId::RestoreBinder => &icons::UPLOAD,
            CommandId::SpellCheck => &icons::DOC_TEXT,
            CommandId::OnlineTemplates => &icons::TEMPLATES,
            CommandId::AiInstallSkill => &icons::HELP_CIRCLE,
            CommandId::ExportPdf => &icons::PRINT,
            CommandId::CycleTheme
            | CommandId::ThemeSage
            | CommandId::ThemeBlue
            | CommandId::ThemeSlate
            | CommandId::ThemePlum
            | CommandId::ThemeDark => &icons::PALETTE,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonGroupConfig {
    pub id: String,
    pub label: String,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub builtin_key: Option<String>,
    #[serde(default)]
    pub commands: Vec<CommandId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonTabConfig {
    pub id: String,
    pub label: String,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub builtin: Option<RibbonTab>,
    #[serde(default)]
    pub groups: Vec<RibbonGroupConfig>,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonConfig {
    #[serde(default = "default_qat")]
    pub qat: Vec<CommandId>,
    #[serde(default = "default_tabs")]
    pub tabs: Vec<RibbonTabConfig>,
    #[serde(default = "default_next_id")]
    pub next_custom_id: u64,
}

fn default_next_id() -> u64 {
    1
}

pub fn default_qat() -> Vec<CommandId> {
    vec![CommandId::Save, CommandId::Undo, CommandId::Redo]
}

fn grp(id: &str, label: &str, commands: Vec<CommandId>) -> RibbonGroupConfig {
    RibbonGroupConfig {
        id: id.into(),
        label: label.into(),
        visible: true,
        builtin_key: Some(id.into()),
        commands,
    }
}

pub fn default_groups_for(tab_id: &str) -> Option<Vec<RibbonGroupConfig>> {
    match tab_id {
        "file" => Some(vec![
            grp("file-workbook", "Workbook", vec![
                CommandId::NewSheet,
                CommandId::Save,
                CommandId::DuplicateSheet,
                CommandId::DeleteSheet,
            ]),
            grp("file-templates", "Templates", vec![
                CommandId::Templates,
                CommandId::SaveAsTemplate,
            ]),
            grp("file-io", "Import / Export", vec![
                CommandId::ImportQfx,
                CommandId::ExportCsv,
            ]),
            grp("file-sync", "Cloud Sync", vec![
                CommandId::SyncMenu,
                CommandId::SyncNow,
                CommandId::ShowSyncFolder,
            ]),
        ]),
        "home" => Some(vec![
            grp("home-clipboard", "Clipboard", vec![
                CommandId::Paste,
                CommandId::Cut,
                CommandId::Copy,
                CommandId::ClearFormatting,
            ]),
            grp("home-font", "Font", vec![
                CommandId::FormatMenu,
                CommandId::Bold,
                CommandId::Italic,
                CommandId::TextColor,
                CommandId::FillColor,
                CommandId::ClearFormatting,
                CommandId::FormatCurrency,
                CommandId::FormatPercent,
                CommandId::FormatNumber,
            ]),
            grp("home-alignment", "Alignment", vec![
                CommandId::AlignTop,
                CommandId::AlignMiddle,
                CommandId::AlignBottom,
                CommandId::AlignLeft,
                CommandId::AlignCenter,
                CommandId::AlignRight,
            ]),
            grp("home-cells", "Cells", vec![
                CommandId::InsertRow,
                CommandId::DeleteRow,
                CommandId::InsertCol,
                CommandId::DeleteCol,
            ]),
            grp("home-styles", "Styles", vec![
                CommandId::StyleHeader,
                CommandId::StyleTotal,
                CommandId::StyleHighlight,
                CommandId::StyleNote,
            ]),
            grp("home-tools", "Tools", vec![
                CommandId::FunctionsMenu,
                CommandId::ToggleCharts,
                CommandId::MoreMenu,
            ]),
        ]),
        "insert" => Some(vec![
            grp("insert-charts", "Charts", vec![
                CommandId::AddChart,
                CommandId::ToggleCharts,
            ]),
            grp("insert-sheets", "Sheets", vec![
                CommandId::NewSheet,
                CommandId::Templates,
                CommandId::DuplicateSheet,
            ]),
            grp("insert-data", "Data", vec![
                CommandId::ImportQfx,
                CommandId::ExportCsv,
            ]),
            grp("insert-organize", "Organize", vec![
                CommandId::NewFolder,
                CommandId::SaveAsTemplate,
            ]),
        ]),
        "formulas" => Some(vec![
            grp("formulas-autosum", "AutoSum", vec![
                CommandId::AutoSum,
                CommandId::FnAverage,
                CommandId::FnCount,
                CommandId::FnMax,
            ]),
            grp("formulas-logic", "Logic & Lookup", vec![
                CommandId::FnIf,
                CommandId::FnCountIf,
                CommandId::FnSumIf,
                CommandId::FnVlookup,
            ]),
            grp("formulas-date", "Date", vec![
                CommandId::FnToday,
                CommandId::FnDays,
            ]),
            grp("formulas-library", "Library", vec![
                CommandId::FunctionsMenu,
                CommandId::ClearCell,
            ]),
        ]),
        "data" => Some(vec![
            grp("data-get", "Get & Transform", vec![
                CommandId::ImportQfx,
                CommandId::ImportCsv,
                CommandId::ExportCsv,
            ]),
            grp("data-refresh", "Queries", vec![
                CommandId::RefreshAll,
                CommandId::SyncMenu,
            ]),
            grp("data-sort", "Sort & Filter", vec![
                CommandId::SortAsc,
                CommandId::SortDesc,
                CommandId::ToggleFilter,
                CommandId::ClearFilter,
                CommandId::ReapplyFilter,
            ]),
            grp("data-tools", "Data Tools", vec![
                CommandId::RemoveDuplicates,
                CommandId::TextToColumns,
                CommandId::TrimSpaces,
                CommandId::FillDown,
                CommandId::DataValidation,
            ]),
            grp("data-outline", "Outline", vec![
                CommandId::SubtotalRow,
                CommandId::GroupRows,
                CommandId::FreezeHeader,
                CommandId::ColumnStats,
            ]),
        ]),
        "view" => Some(vec![
            grp("view-display", "Ribbon Display", vec![
                CommandId::RibbonFull,
                CommandId::RibbonIcons,
                CommandId::RibbonHidden,
                CommandId::CustomizeRibbon,
            ]),
            grp("view-panels", "Panels", vec![
                CommandId::ToggleSidebar,
                CommandId::ToggleCharts,
            ]),
            grp("view-sheet", "Sheet Options", vec![
                CommandId::ZebraStriping,
                CommandId::CycleGridLines,
                CommandId::FreezeHeader,
                CommandId::FreezeFirstCol,
                CommandId::AutoFitAllCols,
                CommandId::ToggleSummaryFooter,
                CommandId::ColumnChooser,
            ]),
            grp("view-page", "Page Layout", vec![
                CommandId::PageSetupMenu,
                CommandId::TogglePageBreaks,
                CommandId::PrintPreview,
                CommandId::ExportPrintHtml,
            ]),
            grp("view-zoom", "Zoom", vec![
                CommandId::ZoomOut,
                CommandId::ZoomReset,
                CommandId::ZoomIn,
            ]),
        ]),
        _ => None,
    }
}

pub fn default_tabs() -> Vec<RibbonTabConfig> {
    vec![
        RibbonTabConfig {
            id: "file".into(),
            label: "File".into(),
            visible: true,
            builtin: Some(RibbonTab::File),
            groups: default_groups_for("file").unwrap_or_default(),
        },
        RibbonTabConfig {
            id: "home".into(),
            label: "Home".into(),
            visible: true,
            builtin: Some(RibbonTab::Home),
            groups: default_groups_for("home").unwrap_or_default(),
        },
        RibbonTabConfig {
            id: "insert".into(),
            label: "Insert".into(),
            visible: true,
            builtin: Some(RibbonTab::Insert),
            groups: default_groups_for("insert").unwrap_or_default(),
        },
        RibbonTabConfig {
            id: "formulas".into(),
            label: "Formulas".into(),
            visible: true,
            builtin: Some(RibbonTab::Formulas),
            groups: default_groups_for("formulas").unwrap_or_default(),
        },
        RibbonTabConfig {
            id: "data".into(),
            label: "Data".into(),
            visible: true,
            builtin: Some(RibbonTab::Data),
            groups: default_groups_for("data").unwrap_or_default(),
        },
        RibbonTabConfig {
            id: "view".into(),
            label: "View".into(),
            visible: true,
            builtin: Some(RibbonTab::View),
            groups: default_groups_for("view").unwrap_or_default(),
        },
    ]
}

impl Default for RibbonConfig {
    fn default() -> Self {
        Self {
            qat: default_qat(),
            tabs: default_tabs(),
            next_custom_id: 1,
        }
    }
}

impl RibbonConfig {
    /// Returns true if this group still has the exact default command list for its built-in key
    /// (allowing the UI to render the rich bespoke cluster, and automatically switching to the
    /// user's customized command list as soon as they add, remove, or reorder commands).
    pub fn is_unmodified_builtin_group(group: &RibbonGroupConfig) -> bool {
        let Some(bkey) = &group.builtin_key else {
            return false;
        };
        let tab_id = bkey.split('-').next().unwrap_or("");
        let Some(defaults) = default_groups_for(tab_id) else {
            return false;
        };
        defaults
            .iter()
            .find(|g| g.id == *bkey)
            .is_some_and(|g| g.commands == group.commands)
    }

    pub fn add_custom_group(&mut self, tab_idx: usize) -> Option<(usize, usize)> {
        let tab = self.tabs.get_mut(tab_idx)?;
        let n = self.next_custom_id;
        self.next_custom_id += 1;
        tab.groups.push(RibbonGroupConfig {
            id: format!("custom-grp-{n}"),
            label: format!("Group {n}"),
            visible: true,
            builtin_key: None,
            commands: Vec::new(),
        });
        Some((tab_idx, tab.groups.len() - 1))
    }

    pub fn add_custom_tab(&mut self) -> usize {
        let n = self.next_custom_id;
        self.next_custom_id += 1;
        let grp_id = format!("custom-grp-{n}-1");
        self.tabs.push(RibbonTabConfig {
            id: format!("custom-tab-{n}"),
            label: format!("Tab {n}"),
            visible: true,
            builtin: None,
            groups: vec![RibbonGroupConfig {
                id: grp_id,
                label: "Custom".into(),
                visible: true,
                builtin_key: None,
                commands: Vec::new(),
            }],
        });
        self.tabs.len() - 1
    }

    pub fn tab_by_id(&self, id: &str) -> Option<&RibbonTabConfig> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn first_visible_tab_id(&self) -> String {
        self.tabs
            .iter()
            .find(|t| t.visible)
            .map(|t| t.id.clone())
            .unwrap_or_else(|| "home".into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CustomizePane {
    #[default]
    Ribbon,
    QuickAccess,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CustomizeTarget {
    Tab(usize),
    Group(usize, usize),
    GroupCmd(usize, usize, usize),
    QatItem(usize),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_roundtrips_json() {
        let cfg = RibbonConfig::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let back: RibbonConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(cfg, back);
        assert_eq!(back.qat.len(), 3);
        assert_eq!(back.tabs.len(), 6);
        assert!(RibbonConfig::is_unmodified_builtin_group(&back.tabs[1].groups[1]));
    }

    #[test]
    fn modifying_group_commands_marks_customized() {
        let mut cfg = RibbonConfig::default();
        cfg.tabs[1].groups[1].commands.push(CommandId::AutoSum);
        assert!(!RibbonConfig::is_unmodified_builtin_group(&cfg.tabs[1].groups[1]));
    }

    #[test]
    fn add_custom_tab_and_group() {
        let mut cfg = RibbonConfig::default();
        let ti = cfg.add_custom_tab();
        assert_eq!(cfg.tabs.len(), 7);
        assert_eq!(cfg.tabs[ti].groups.len(), 1);
        let (_, gi) = cfg.add_custom_group(ti).unwrap();
        assert_eq!(gi, 1);
        assert_eq!(cfg.tabs[ti].groups.len(), 2);
    }

    #[test]
    fn command_filter_matches_category_and_query() {
        assert!(CommandId::Bold.matches_filter(CommandCategory::Formatting, ""));
        assert!(!CommandId::Bold.matches_filter(CommandCategory::Formulas, ""));
        assert!(CommandId::InsertRow.matches_filter(CommandCategory::All, "row"));
        assert!(CommandId::AutoSum.matches_filter(CommandCategory::Popular, "sum"));
    }
}
