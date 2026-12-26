use crate::model::{CellStyle, ChartKind, ChartSpec, CustomTemplate, Folder, HAlign, NumberFormat, Sheet, Workbook};

pub fn default_templates() -> Vec<CustomTemplate> {
    TemplateKind::ALL
        .iter()
        .enumerate()
        .map(|(i, k)| CustomTemplate {
            id: (i + 1) as u64,
            name: k.name().into(),
            category: k.category().into(),
            description: k.description().into(),
            badge_color: k.badge_color(),
            sheet: k.build(10_000 + i as u64),
        })
        .collect()
}

pub fn default_workbook() -> Workbook {
    let mut budget = monthly_budget(1);
    budget.folder_id = Some(1);
    let mut lisbon = lisbon_in_april(2);
    lisbon.folder_id = Some(2);
    let templates = default_templates();
    let next_template_id = templates.len() as u64 + 1;
    Workbook {
        sheets: vec![budget, lisbon],
        active_id: 2,
        next_id: 3,
        folders: vec![
            Folder { id: 1, name: "Finance".into(), is_smart: false, filter_query: String::new() },
            Folder { id: 2, name: "Travel".into(), is_smart: false, filter_query: String::new() },
        ],
        active_folder: None,
        next_folder_id: 3,
        templates,
        next_template_id,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateKind {
    MonthlyBudget,
    SavingsPlan,
    InvestmentMonitoring,
    Recipes,
    TripPlanner,
    DebtPayoff,
    NetWorth,
    Subscriptions,
    FreelanceInvoice,
    HabitTracker,
    ProjectTracker,
    FitnessMacros,
    CheckbookRegister,
    BiweeklyBudget,
}

impl TemplateKind {
    pub const ALL: &'static [TemplateKind] = &[
        TemplateKind::MonthlyBudget,
        TemplateKind::BiweeklyBudget,
        TemplateKind::SavingsPlan,
        TemplateKind::InvestmentMonitoring,
        TemplateKind::Recipes,
        TemplateKind::TripPlanner,
        TemplateKind::DebtPayoff,
        TemplateKind::NetWorth,
        TemplateKind::Subscriptions,
        TemplateKind::FreelanceInvoice,
        TemplateKind::HabitTracker,
        TemplateKind::ProjectTracker,
        TemplateKind::FitnessMacros,
        TemplateKind::CheckbookRegister,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            TemplateKind::MonthlyBudget => "Monthly Budget",
            TemplateKind::SavingsPlan => "Savings Plan",
            TemplateKind::InvestmentMonitoring => "Investment Monitoring",
            TemplateKind::Recipes => "Recipes",
            TemplateKind::TripPlanner => "Trip Planner",
            TemplateKind::DebtPayoff => "Debt Payoff",
            TemplateKind::NetWorth => "Net Worth",
            TemplateKind::Subscriptions => "Subscriptions",
            TemplateKind::FreelanceInvoice => "Freelance Invoice",
            TemplateKind::HabitTracker => "Habit Tracker",
            TemplateKind::ProjectTracker => "Project Tracker",
            TemplateKind::FitnessMacros => "Fitness & Macros",
            TemplateKind::CheckbookRegister => "Checkbook Register",
            TemplateKind::BiweeklyBudget => "Biweekly Budget",
        }
    }

    pub fn category(&self) -> &'static str {
        match self {
            TemplateKind::MonthlyBudget
            | TemplateKind::SavingsPlan
            | TemplateKind::InvestmentMonitoring
            | TemplateKind::DebtPayoff
            | TemplateKind::NetWorth
            | TemplateKind::Subscriptions
            | TemplateKind::CheckbookRegister
            | TemplateKind::BiweeklyBudget => "Finance",
            TemplateKind::FreelanceInvoice | TemplateKind::ProjectTracker => "Work",
            TemplateKind::Recipes
            | TemplateKind::TripPlanner
            | TemplateKind::HabitTracker
            | TemplateKind::FitnessMacros => "Personal",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            TemplateKind::MonthlyBudget => "Budget vs. actual, remaining, share % & spending chart.",
            TemplateKind::SavingsPlan => "Goal targets, progress %, months left & visual bar chart.",
            TemplateKind::InvestmentMonitoring => "Holdings, value, gain/loss, return % & allocation chart.",
            TemplateKind::Recipes => "Scale ingredients by servings with cost breakdown chart.",
            TemplateKind::TripPlanner => "Itinerary dates, locations, costs, status & expense chart.",
            TemplateKind::DebtPayoff => "Balances, APR, payoff timeline & debt comparison chart.",
            TemplateKind::NetWorth => "Assets vs. liabilities snapshot with net worth breakdown.",
            TemplateKind::Subscriptions => "Monthly & annual recurring costs with spend chart.",
            TemplateKind::FreelanceInvoice => "Hours, rates, subtotal, tax & line-item value chart.",
            TemplateKind::HabitTracker => "7-day weekly grid with completion % & progress chart.",
            TemplateKind::ProjectTracker => "Tasks, owners, priority, hours variance & effort chart.",
            TemplateKind::FitnessMacros => "Meal log with calories, macros & daily intake breakdown.",
            TemplateKind::CheckbookRegister => "Running balance ledger with QFX / OFX bank import.",
            TemplateKind::BiweeklyBudget => "2-paycheck summary with Donut & Budget vs. Actual charts.",
        }
    }

    pub fn badge_color(&self) -> u32 {
        match self {
            TemplateKind::MonthlyBudget => 0xDCECE0,
            TemplateKind::SavingsPlan => 0xDCE7FA,
            TemplateKind::InvestmentMonitoring => 0xECE7FB,
            TemplateKind::Recipes => 0xFDF2C6,
            TemplateKind::TripPlanner => 0xD9F0DC,
            TemplateKind::DebtPayoff => 0xFBE4E4,
            TemplateKind::NetWorth => 0xDCECE0,
            TemplateKind::Subscriptions => 0xE6EAF8,
            TemplateKind::FreelanceInvoice => 0xF4EEE1,
            TemplateKind::HabitTracker => 0xDCF2F0,
            TemplateKind::ProjectTracker => 0xDCE7FA,
            TemplateKind::FitnessMacros => 0xFDF2C6,
            TemplateKind::CheckbookRegister => 0xD9F0DC,
            TemplateKind::BiweeklyBudget => 0xDCE7FA,
        }
    }

    pub fn build(&self, id: u64) -> Sheet {
        let mut s = match self {
            TemplateKind::MonthlyBudget => monthly_budget(id),
            TemplateKind::SavingsPlan => savings_plan(id),
            TemplateKind::InvestmentMonitoring => investment_monitoring(id),
            TemplateKind::Recipes => recipes(id),
            TemplateKind::TripPlanner => lisbon_in_april(id),
            TemplateKind::DebtPayoff => debt_payoff(id),
            TemplateKind::NetWorth => net_worth(id),
            TemplateKind::Subscriptions => subscriptions(id),
            TemplateKind::FreelanceInvoice => freelance_invoice(id),
            TemplateKind::HabitTracker => habit_tracker(id),
            TemplateKind::ProjectTracker => project_tracker(id),
            TemplateKind::FitnessMacros => fitness_macros(id),
            TemplateKind::CheckbookRegister => checkbook_register(id),
            TemplateKind::BiweeklyBudget => biweekly_budget(id),
        };
        s.time_label = "Just now".into();
        s
    }
}

fn header_style(align: HAlign) -> CellStyle {
    CellStyle {
        bold: true,
        italic: false,
        align,
        format: NumberFormat::Automatic,
        text_color: Some(0x1F2320),
        fill_color: Some(0xF1F3F1),
        ..CellStyle::default()
    }
}

fn status_style(fill: u32) -> CellStyle {
    CellStyle {
        bold: false,
        italic: false,
        align: HAlign::Center,
        format: NumberFormat::Automatic,
        text_color: Some(0x283029),
        fill_color: Some(fill),
        ..CellStyle::default()
    }
}

fn currency_style(bold: bool) -> CellStyle {
    CellStyle {
        bold,
        italic: false,
        align: HAlign::Right,
        format: NumberFormat::Currency,
        text_color: None,
        fill_color: None,
        ..CellStyle::default()
    }
}

fn percent_style(bold: bool) -> CellStyle {
    CellStyle {
        bold,
        italic: false,
        align: HAlign::Right,
        format: NumberFormat::Percent,
        text_color: None,
        fill_color: None,
        ..CellStyle::default()
    }
}

fn int_style(bold: bool) -> CellStyle {
    CellStyle {
        bold,
        italic: false,
        align: HAlign::Right,
        format: NumberFormat::Integer,
        text_color: None,
        fill_color: None,
        ..CellStyle::default()
    }
}

fn total_fill(st: CellStyle) -> CellStyle {
    CellStyle { bold: true, fill_color: Some(0xF1F3F1), ..st }
}

fn lisbon_in_april(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Lisbon in April", "Yesterday");
    s.col_widths = vec![106.0, 178.0, 138.0, 96.0, 96.0, 92.0, 92.0, 96.0, 96.0, 96.0, 96.0, 96.0];

    s.set_cell(0, 0, "Date", header_style(HAlign::Left));
    s.set_cell(1, 0, "Plan", header_style(HAlign::Left));
    s.set_cell(2, 0, "Where", header_style(HAlign::Left));
    s.set_cell(3, 0, "Cost", header_style(HAlign::Right));
    s.set_cell(4, 0, "Status", header_style(HAlign::Center));

    let date_style = CellStyle { align: HAlign::Right, ..CellStyle::default() };
    let text_style = CellStyle::default();

    let rows: &[(&str, &str, &str, &str, &str, u32)] = &[
        ("Apr 10, 2027", "Flight to Lisbon", "TAP 204", "612", "Booked", 0xD9F0DC),
        ("Apr 11, 2027", "Tile museum and lunch", "Museu do Azulejo", "48", "Booked", 0xD9F0DC),
        ("Apr 12, 2027", "Day trip to Sintra", "Rossio station", "95", "To book", 0xFDF2C6),
        ("Apr 13, 2027", "Surf lesson", "Costa da Caparica", "70", "To book", 0xFDF2C6),
        ("Apr 14, 2027", "Fado and dinner", "Alfama", "110", "Idea", 0xDCE7FA),
        ("Apr 15, 2027", "Train to Porto", "Santa Apolónia", "38", "To book", 0xFDF2C6),
        ("Apr 18, 2027", "Flight home", "TAP 201", "0", "Booked", 0xD9F0DC),
    ];

    for (i, (date, plan, loc, cost, status, color)) in rows.iter().enumerate() {
        let r = i + 1;
        s.set_cell(0, r, *date, date_style);
        s.set_cell(1, r, *plan, text_style);
        s.set_cell(2, r, *loc, text_style);
        s.set_cell(3, r, *cost, currency_style(false));
        s.set_cell(4, r, *status, status_style(*color));
    }

    s.set_cell(2, 8, "Total", CellStyle { bold: true, ..CellStyle::default() });
    s.set_cell(3, 8, "=SUM(D2:D8)", currency_style(true));
    s.set_cell(2, 9, "Per day", CellStyle::default());
    s.set_cell(3, 9, "=ROUND(D9/9, 2)", currency_style(false));

    s.charts = vec![ChartSpec {
        title: "Trip Cost by Activity".into(),
        kind: ChartKind::HorizontalBar,
        label_col: 1,
        value_col: 3,
        value_col_2: None,
        series_names: None,
        start_row: 1,
        end_row: 7,
        color: 0x2E7D4F,
    }];

    s.recalc();
    s
}

fn monthly_budget(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Monthly Budget", "5:19 PM");
    s.col_widths = vec![145.0, 114.0, 114.0, 114.0, 96.0, 96.0, 96.0, 96.0, 96.0, 96.0, 96.0, 96.0];

    s.set_cell(0, 0, "Category", header_style(HAlign::Left));
    s.set_cell(1, 0, "Budget", header_style(HAlign::Right));
    s.set_cell(2, 0, "Actual", header_style(HAlign::Right));
    s.set_cell(3, 0, "Remaining", header_style(HAlign::Right));
    s.set_cell(4, 0, "Share", header_style(HAlign::Right));

    let items: &[(&str, &str, &str)] = &[
        ("Rent", "1850", "1850"),
        ("Groceries", "520", "468.40"),
        ("Dining out", "260", "214.80"),
        ("Utilities", "180", "162.50"),
        ("Transit", "120", "98.00"),
        ("Savings", "600", "600"),
    ];

    for (i, (cat, budget, actual)) in items.iter().enumerate() {
        let r = i + 1;
        let row_1 = r + 1;
        s.set_cell(0, r, *cat, CellStyle::default());
        s.set_cell(1, r, *budget, currency_style(false));
        s.set_cell(2, r, *actual, currency_style(false));
        s.set_cell(3, r, format!("=B{row_1}-C{row_1}"), currency_style(false));
        s.set_cell(4, r, format!("=C{row_1}/$C$8"), percent_style(false));
    }

    s.set_cell(0, 7, "Total", total_fill(CellStyle::default()));
    s.set_cell(1, 7, "=SUM(B2:B7)", total_fill(currency_style(true)));
    s.set_cell(2, 7, "=SUM(C2:C7)", total_fill(currency_style(true)));
    s.set_cell(3, 7, "=SUM(D2:D7)", total_fill(currency_style(true)));
    s.set_cell(4, 7, "=SUM(E2:E7)", total_fill(percent_style(true)));

    s.charts = vec![
        ChartSpec {
            title: "Actual Spending".into(),
            kind: ChartKind::Bar,
            label_col: 0,
            value_col: 2,
            value_col_2: None,
            series_names: None,
            start_row: 1,
            end_row: 6,
            color: 0x2E7D4F,
        },
        ChartSpec {
            title: "Share of Budget".into(),
            kind: ChartKind::Breakdown,
            label_col: 0,
            value_col: 2,
            value_col_2: None,
            series_names: None,
            start_row: 1,
            end_row: 6,
            color: 0x2E7D4F,
        },
    ];

    s.recalc();
    s
}

fn savings_plan(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Savings Plan", "Just now");
    s.col_widths = vec![156.0, 102.0, 102.0, 96.0, 88.0, 96.0, 104.0, 92.0, 92.0, 92.0, 92.0, 92.0];

    s.set_cell(0, 0, "Goal", header_style(HAlign::Left));
    s.set_cell(1, 0, "Target", header_style(HAlign::Right));
    s.set_cell(2, 0, "Saved", header_style(HAlign::Right));
    s.set_cell(3, 0, "Monthly", header_style(HAlign::Right));
    s.set_cell(4, 0, "Progress", header_style(HAlign::Right));
    s.set_cell(5, 0, "Months Left", header_style(HAlign::Right));
    s.set_cell(6, 0, "Status", header_style(HAlign::Center));

    let goals: &[(&str, &str, &str, &str)] = &[
        ("Emergency Fund", "15000", "11250", "500"),
        ("Japan Trip", "4500", "3200", "350"),
        ("New Laptop", "2400", "2400", "200"),
        ("Home Down Payment", "60000", "18500", "1200"),
        ("Car Maintenance", "1800", "900", "150"),
    ];

    for (i, (goal, target, saved, monthly)) in goals.iter().enumerate() {
        let r = i + 1;
        let rn = r + 1;
        s.set_cell(0, r, *goal, CellStyle::default());
        s.set_cell(1, r, *target, currency_style(false));
        s.set_cell(2, r, *saved, currency_style(false));
        s.set_cell(3, r, *monthly, currency_style(false));
        s.set_cell(4, r, format!("=IF(B{rn}>0, C{rn}/B{rn}, 0)"), percent_style(false));
        s.set_cell(
            5,
            r,
            format!("=IF(C{rn}>=B{rn}, 0, IF(D{rn}>0, CEILING((B{rn}-C{rn})/D{rn}, 1), 0))"),
            int_style(false),
        );
        let fill = if *saved == *target { 0xD9F0DC } else if i == 0 || i == 1 { 0xDCE7FA } else { 0xFDF2C6 };
        s.set_cell(
            6,
            r,
            format!(r#"=IF(C{rn}>=B{rn}, "Funded", IF(C{rn}/B{rn}>=0.7, "Almost there", "Saving"))"#),
            status_style(fill),
        );
    }

    s.set_cell(0, 6, "Total", total_fill(CellStyle::default()));
    s.set_cell(1, 6, "=SUM(B2:B6)", total_fill(currency_style(true)));
    s.set_cell(2, 6, "=SUM(C2:C6)", total_fill(currency_style(true)));
    s.set_cell(3, 6, "=SUM(D2:D6)", total_fill(currency_style(true)));
    s.set_cell(4, 6, "=IF(B7>0, C7/B7, 0)", total_fill(percent_style(true)));
    s.set_cell(5, 6, "=MAX(F2:F6)", total_fill(int_style(true)));
    s.set_cell(6, 6, "", total_fill(CellStyle::default()));

    s.charts = vec![ChartSpec {
        title: "Saved by Goal".into(),
        kind: ChartKind::HorizontalBar,
        label_col: 0,
        value_col: 2,
        value_col_2: None,
        series_names: None,
        start_row: 1,
        end_row: 5,
        color: 0x3B73C6,
    }];

    s.recalc();
    s
}

fn investment_monitoring(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Investment Monitoring", "Just now");
    s.col_widths = vec![74.0, 145.0, 68.0, 86.0, 86.0, 102.0, 96.0, 94.0, 82.0, 90.0, 90.0, 90.0];

    s.set_cell(0, 0, "Ticker", header_style(HAlign::Left));
    s.set_cell(1, 0, "Asset", header_style(HAlign::Left));
    s.set_cell(2, 0, "Shares", header_style(HAlign::Right));
    s.set_cell(3, 0, "Avg Cost", header_style(HAlign::Right));
    s.set_cell(4, 0, "Price", header_style(HAlign::Right));
    s.set_cell(5, 0, "Value", header_style(HAlign::Right));
    s.set_cell(6, 0, "Cost Basis", header_style(HAlign::Right));
    s.set_cell(7, 0, "Gain / Loss", header_style(HAlign::Right));
    s.set_cell(8, 0, "Return", header_style(HAlign::Right));

    let holdings: &[(&str, &str, &str, &str, &str)] = &[
        ("VTI", "Total US Market ETF", "42", "228.50", "284.10"),
        ("VXUS", "Intl Stock ETF", "60", "57.20", "64.80"),
        ("BND", "Total Bond ETF", "35", "74.00", "72.40"),
        ("AAPL", "Apple Inc.", "18", "172.00", "229.50"),
        ("MSFT", "Microsoft Corp.", "10", "355.00", "428.00"),
    ];

    for (i, (ticker, asset, shares, avg_cost, price)) in holdings.iter().enumerate() {
        let r = i + 1;
        let rn = r + 1;
        s.set_cell(0, r, *ticker, CellStyle { bold: true, ..CellStyle::default() });
        s.set_cell(1, r, *asset, CellStyle::default());
        s.set_cell(2, r, *shares, CellStyle { align: HAlign::Right, format: NumberFormat::Number, ..CellStyle::default() });
        s.set_cell(3, r, *avg_cost, currency_style(false));
        s.set_cell(4, r, *price, currency_style(false));
        s.set_cell(5, r, format!("=C{rn}*E{rn}"), currency_style(false));
        s.set_cell(6, r, format!("=C{rn}*D{rn}"), currency_style(false));
        let gl_color = if *ticker == "BND" { Some(0xB42318) } else { Some(0x236B42) };
        s.set_cell(7, r, format!("=F{rn}-G{rn}"), CellStyle { text_color: gl_color, ..currency_style(false) });
        s.set_cell(8, r, format!("=IF(G{rn}>0, H{rn}/G{rn}, 0)"), CellStyle { text_color: gl_color, ..percent_style(false) });
    }

    s.set_cell(0, 6, "Total", total_fill(CellStyle::default()));
    for c in 1..5 {
        s.set_cell(c, 6, "", total_fill(CellStyle::default()));
    }
    s.set_cell(5, 6, "=SUM(F2:F6)", total_fill(currency_style(true)));
    s.set_cell(6, 6, "=SUM(G2:G6)", total_fill(currency_style(true)));
    s.set_cell(7, 6, "=SUM(H2:H6)", total_fill(CellStyle { text_color: Some(0x236B42), ..currency_style(true) }));
    s.set_cell(8, 6, "=IF(G7>0, H7/G7, 0)", total_fill(CellStyle { text_color: Some(0x236B42), ..percent_style(true) }));

    s.charts = vec![
        ChartSpec {
            title: "Portfolio Value".into(),
            kind: ChartKind::Bar,
            label_col: 0,
            value_col: 5,
            value_col_2: None,
            series_names: None,
            start_row: 1,
            end_row: 5,
            color: 0x6941C6,
        },
        ChartSpec {
            title: "Allocation Breakdown".into(),
            kind: ChartKind::Breakdown,
            label_col: 0,
            value_col: 5,
            value_col_2: None,
            series_names: None,
            start_row: 1,
            end_row: 5,
            color: 0x6941C6,
        },
    ];

    s.recalc();
    s
}

fn recipes(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Recipes", "Just now");
    s.col_widths = vec![168.0, 92.0, 78.0, 94.0, 98.0, 102.0, 96.0, 92.0, 92.0, 92.0, 92.0, 92.0];

    s.set_cell(0, 0, "Recipe", header_style(HAlign::Left));
    s.set_cell(1, 0, "Lemon Herb Pasta", CellStyle { bold: true, fill_color: Some(0xD9F0DC), ..CellStyle::default() });
    s.set_cell(0, 1, "Servings", header_style(HAlign::Left));
    s.set_cell(1, 1, "4", CellStyle { bold: true, align: HAlign::Right, format: NumberFormat::Integer, fill_color: Some(0xFDF2C6), ..CellStyle::default() });
    s.set_cell(2, 1, "Base", header_style(HAlign::Center));
    s.set_cell(3, 1, "4", int_style(false));

    s.set_cell(0, 3, "Ingredient", header_style(HAlign::Left));
    s.set_cell(1, 3, "Base Qty", header_style(HAlign::Right));
    s.set_cell(2, 3, "Unit", header_style(HAlign::Center));
    s.set_cell(3, 3, "Scaled Qty", header_style(HAlign::Right));
    s.set_cell(4, 3, "Unit Cost", header_style(HAlign::Right));
    s.set_cell(5, 3, "Est. Cost", header_style(HAlign::Right));

    let items: &[(&str, &str, &str, &str)] = &[
        ("Spaghetti", "12", "oz", "0.22"),
        ("Olive oil", "3", "tbsp", "0.25"),
        ("Garlic cloves", "4", "clove", "0.18"),
        ("Fresh lemon", "1", "whole", "0.85"),
        ("Parmesan", "0.75", "cup", "2.40"),
        ("Fresh parsley", "0.5", "bunch", "1.50"),
    ];

    for (i, (name, qty, unit, cost)) in items.iter().enumerate() {
        let r = i + 4;
        let rn = r + 1;
        s.set_cell(0, r, *name, CellStyle::default());
        s.set_cell(1, r, *qty, CellStyle { align: HAlign::Right, format: NumberFormat::Number, ..CellStyle::default() });
        s.set_cell(2, r, *unit, CellStyle { align: HAlign::Center, text_color: Some(0x6B726D), ..CellStyle::default() });
        s.set_cell(3, r, format!("=ROUND(B{rn}*($B$2/$D$2), 2)"), CellStyle { align: HAlign::Right, format: NumberFormat::Number, ..CellStyle::default() });
        s.set_cell(4, r, *cost, currency_style(false));
        s.set_cell(5, r, format!("=D{rn}*E{rn}"), currency_style(false));
    }

    s.set_cell(0, 10, "Total Cost", total_fill(CellStyle::default()));
    s.set_cell(5, 10, "=SUM(F5:F10)", total_fill(currency_style(true)));
    s.set_cell(0, 11, "Cost per Serving", CellStyle::default());
    s.set_cell(5, 11, "=IF(B2>0, F11/B2, 0)", currency_style(false));

    s.charts = vec![ChartSpec {
        title: "Ingredient Cost".into(),
        kind: ChartKind::HorizontalBar,
        label_col: 0,
        value_col: 5,
        value_col_2: None,
        series_names: None,
        start_row: 4,
        end_row: 9,
        color: 0xC48A1D,
    }];

    s.recalc();
    s
}

fn debt_payoff(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Debt Payoff", "Just now");
    s.col_widths = vec![156.0, 108.0, 78.0, 100.0, 96.0, 100.0, 98.0, 92.0, 92.0, 92.0, 92.0, 92.0];

    s.set_cell(0, 0, "Account", header_style(HAlign::Left));
    s.set_cell(1, 0, "Balance", header_style(HAlign::Right));
    s.set_cell(2, 0, "APR", header_style(HAlign::Right));
    s.set_cell(3, 0, "Min Pay", header_style(HAlign::Right));
    s.set_cell(4, 0, "Extra", header_style(HAlign::Right));
    s.set_cell(5, 0, "Total Pay", header_style(HAlign::Right));
    s.set_cell(6, 0, "Est. Months", header_style(HAlign::Right));

    let debts: &[(&str, &str, &str, &str, &str)] = &[
        ("Credit Card", "3200", "0.219", "95", "205"),
        ("Auto Loan", "11400", "0.064", "285", "65"),
        ("Student Loan", "16800", "0.052", "210", "40"),
        ("Laptop 0%", "900", "0.0", "100", "0"),
    ];

    for (i, (acct, bal, apr, min_p, extra)) in debts.iter().enumerate() {
        let r = i + 1;
        let rn = r + 1;
        s.set_cell(0, r, *acct, CellStyle::default());
        s.set_cell(1, r, *bal, currency_style(false));
        s.set_cell(2, r, *apr, percent_style(false));
        s.set_cell(3, r, *min_p, currency_style(false));
        s.set_cell(4, r, *extra, currency_style(false));
        s.set_cell(5, r, format!("=D{rn}+E{rn}"), currency_style(false));
        s.set_cell(6, r, format!("=IF(F{rn}>0, CEILING(B{rn}/F{rn}, 1), 0)"), int_style(false));
    }

    s.set_cell(0, 5, "Total", total_fill(CellStyle::default()));
    s.set_cell(1, 5, "=SUM(B2:B5)", total_fill(currency_style(true)));
    s.set_cell(2, 5, "=AVERAGE(C2:C5)", total_fill(percent_style(true)));
    s.set_cell(3, 5, "=SUM(D2:D5)", total_fill(currency_style(true)));
    s.set_cell(4, 5, "=SUM(E2:E5)", total_fill(currency_style(true)));
    s.set_cell(5, 5, "=SUM(F2:F5)", total_fill(currency_style(true)));
    s.set_cell(6, 5, "=MAX(G2:G5)", total_fill(int_style(true)));

    s.charts = vec![ChartSpec {
        title: "Debt Balances".into(),
        kind: ChartKind::Bar,
        label_col: 0,
        value_col: 1,
        value_col_2: None,
        series_names: None,
        start_row: 1,
        end_row: 4,
        color: 0xC4493A,
    }];

    s.recalc();
    s
}

fn net_worth(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Net Worth", "Just now");
    s.col_widths = vec![164.0, 108.0, 118.0, 104.0, 96.0, 96.0, 96.0, 96.0, 96.0, 96.0, 96.0, 96.0];

    s.set_cell(0, 0, "Account", header_style(HAlign::Left));
    s.set_cell(1, 0, "Type", header_style(HAlign::Center));
    s.set_cell(2, 0, "Balance", header_style(HAlign::Right));
    s.set_cell(3, 0, "Share", header_style(HAlign::Right));

    let rows: &[(&str, &str, &str, u32)] = &[
        ("Checking", "Asset", "6400", 0xD9F0DC),
        ("High-Yield Savings", "Asset", "24500", 0xD9F0DC),
        ("401(k)", "Asset", "68200", 0xD9F0DC),
        ("Brokerage", "Asset", "31800", 0xD9F0DC),
        ("Credit Card", "Liability", "2100", 0xFBE4E4),
        ("Auto Loan", "Liability", "11400", 0xFBE4E4),
    ];

    for (i, (acct, kind, bal, fill)) in rows.iter().enumerate() {
        let r = i + 1;
        let rn = r + 1;
        s.set_cell(0, r, *acct, CellStyle::default());
        s.set_cell(1, r, *kind, status_style(*fill));
        s.set_cell(2, r, *bal, currency_style(false));
        s.set_cell(3, r, format!("=C{rn}/$C$8"), percent_style(false));
    }

    s.set_cell(0, 7, "Total Assets", total_fill(CellStyle::default()));
    s.set_cell(1, 7, "", total_fill(CellStyle::default()));
    s.set_cell(2, 7, r#"=SUMIF(B2:B7, "Asset", C2:C7)"#, total_fill(currency_style(true)));
    s.set_cell(3, 7, "=SUM(D2:D5)", total_fill(percent_style(true)));

    s.set_cell(0, 8, "Total Liabilities", CellStyle::default());
    s.set_cell(2, 8, r#"=SUMIF(B2:B7, "Liability", C2:C7)"#, CellStyle { text_color: Some(0xB42318), ..currency_style(false) });

    s.set_cell(0, 9, "Net Worth", CellStyle { bold: true, fill_color: Some(0xDCECE0), ..CellStyle::default() });
    s.set_cell(2, 9, "=C8-C9", CellStyle { text_color: Some(0x236B42), fill_color: Some(0xDCECE0), ..currency_style(true) });

    s.charts = vec![ChartSpec {
        title: "Asset Breakdown".into(),
        kind: ChartKind::Breakdown,
        label_col: 0,
        value_col: 2,
        value_col_2: None,
        series_names: None,
        start_row: 1,
        end_row: 4,
        color: 0x2E7D4F,
    }];

    s.recalc();
    s
}

fn subscriptions(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Subscriptions", "Just now");
    s.col_widths = vec![156.0, 96.0, 92.0, 108.0, 108.0, 100.0, 96.0, 92.0, 92.0, 92.0, 92.0, 92.0];

    s.set_cell(0, 0, "Service", header_style(HAlign::Left));
    s.set_cell(1, 0, "Price", header_style(HAlign::Right));
    s.set_cell(2, 0, "Cycle", header_style(HAlign::Center));
    s.set_cell(3, 0, "Monthly Eq.", header_style(HAlign::Right));
    s.set_cell(4, 0, "Annual Cost", header_style(HAlign::Right));
    s.set_cell(5, 0, "Category", header_style(HAlign::Center));

    let items: &[(&str, &str, &str, &str, u32)] = &[
        ("iCloud+ 2TB", "9.99", "Monthly", "Storage", 0xDCE7FA),
        ("Spotify Duo", "16.99", "Monthly", "Media", 0xD9F0DC),
        ("1Password", "35.88", "Yearly", "Tools", 0xECE7FB),
        ("Domain Names", "48.00", "Yearly", "Work", 0xFDF2C6),
        ("Gym Membership", "54.00", "Monthly", "Health", 0xDCF2F0),
        ("Streaming+", "15.99", "Monthly", "Media", 0xD9F0DC),
    ];

    for (i, (svc, price, cycle, cat, fill)) in items.iter().enumerate() {
        let r = i + 1;
        let rn = r + 1;
        s.set_cell(0, r, *svc, CellStyle::default());
        s.set_cell(1, r, *price, currency_style(false));
        s.set_cell(2, r, *cycle, CellStyle { align: HAlign::Center, ..CellStyle::default() });
        s.set_cell(3, r, format!(r#"=IF(C{rn}="Yearly", B{rn}/12, B{rn})"#), currency_style(false));
        s.set_cell(4, r, format!(r#"=IF(C{rn}="Yearly", B{rn}, B{rn}*12)"#), currency_style(false));
        s.set_cell(5, r, *cat, status_style(*fill));
    }

    s.set_cell(0, 7, "Total", total_fill(CellStyle::default()));
    s.set_cell(1, 7, "", total_fill(CellStyle::default()));
    s.set_cell(2, 7, "", total_fill(CellStyle::default()));
    s.set_cell(3, 7, "=SUM(D2:D7)", total_fill(currency_style(true)));
    s.set_cell(4, 7, "=SUM(E2:E7)", total_fill(currency_style(true)));
    s.set_cell(5, 7, "", total_fill(CellStyle::default()));

    s.charts = vec![ChartSpec {
        title: "Annualized Cost".into(),
        kind: ChartKind::HorizontalBar,
        label_col: 0,
        value_col: 4,
        value_col_2: None,
        series_names: None,
        start_row: 1,
        end_row: 6,
        color: 0x4F5BD5,
    }];

    s.recalc();
    s
}

fn freelance_invoice(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Freelance Invoice", "Just now");
    s.col_widths = vec![200.0, 84.0, 96.0, 112.0, 100.0, 92.0, 92.0, 92.0, 92.0, 92.0, 92.0, 92.0];

    s.set_cell(0, 0, "Description", header_style(HAlign::Left));
    s.set_cell(1, 0, "Hours", header_style(HAlign::Right));
    s.set_cell(2, 0, "Rate", header_style(HAlign::Right));
    s.set_cell(3, 0, "Amount", header_style(HAlign::Right));
    s.set_cell(4, 0, "Status", header_style(HAlign::Center));

    let items: &[(&str, &str, &str, &str, u32)] = &[
        ("Product Design Sprint", "18", "145", "Approved", 0xD9F0DC),
        ("Design System Components", "24", "145", "Approved", 0xD9F0DC),
        ("Interactive Prototype", "12", "150", "Pending", 0xFDF2C6),
        ("Handoff & QA Review", "6", "145", "Pending", 0xFDF2C6),
    ];

    for (i, (desc, hrs, rate, status, fill)) in items.iter().enumerate() {
        let r = i + 1;
        let rn = r + 1;
        s.set_cell(0, r, *desc, CellStyle::default());
        s.set_cell(1, r, *hrs, CellStyle { align: HAlign::Right, format: NumberFormat::Number, ..CellStyle::default() });
        s.set_cell(2, r, *rate, currency_style(false));
        s.set_cell(3, r, format!("=B{rn}*C{rn}"), currency_style(false));
        s.set_cell(4, r, *status, status_style(*fill));
    }

    s.set_cell(2, 6, "Subtotal", CellStyle { bold: true, ..CellStyle::default() });
    s.set_cell(3, 6, "=SUM(D2:D5)", currency_style(true));
    s.set_cell(2, 7, "Tax (8%)", CellStyle::default());
    s.set_cell(3, 7, "=D7*0.08", currency_style(false));
    s.set_cell(2, 8, "Total Due", total_fill(CellStyle::default()));
    s.set_cell(3, 8, "=D7+D8", CellStyle { fill_color: Some(0xDCECE0), text_color: Some(0x236B42), ..currency_style(true) });

    s.charts = vec![ChartSpec {
        title: "Amount by Line Item".into(),
        kind: ChartKind::Bar,
        label_col: 0,
        value_col: 3,
        value_col_2: None,
        series_names: None,
        start_row: 1,
        end_row: 4,
        color: 0x2E7D4F,
    }];

    s.recalc();
    s
}

fn habit_tracker(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Habit Tracker", "Just now");
    s.col_widths = vec![146.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 68.0, 62.0, 78.0, 92.0];

    let headers = ["Habit", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun", "Done", "Goal", "Rate"];
    for (c, h) in headers.iter().enumerate() {
        s.set_cell(c, 0, *h, header_style(if c == 0 { HAlign::Left } else { HAlign::Center }));
    }

    let habits: &[(&str, [u8; 7], u8)] = &[
        ("Morning Walk", [1, 1, 1, 1, 1, 0, 1], 6),
        ("Read 20 min", [1, 0, 1, 1, 1, 1, 1], 6),
        ("Stretch / Yoga", [1, 1, 0, 1, 0, 1, 0], 5),
        ("Drink 2L Water", [1, 1, 1, 1, 1, 1, 1], 7),
        ("Journal", [0, 1, 1, 0, 1, 1, 0], 5),
    ];

    for (i, (name, days, goal)) in habits.iter().enumerate() {
        let r = i + 1;
        let rn = r + 1;
        s.set_cell(0, r, *name, CellStyle::default());
        for (d, &v) in days.iter().enumerate() {
            let fill = if v == 1 { Some(0xD9F0DC) } else { Some(0xF6F7F5) };
            s.set_cell(d + 1, r, v.to_string(), CellStyle { align: HAlign::Center, fill_color: fill, format: NumberFormat::Integer, ..CellStyle::default() });
        }
        s.set_cell(8, r, format!("=SUM(B{rn}:H{rn})"), int_style(true));
        s.set_cell(9, r, goal.to_string(), int_style(false));
        s.set_cell(10, r, format!("=IF(J{rn}>0, I{rn}/J{rn}, 0)"), percent_style(false));
    }

    s.set_cell(0, 6, "Daily Total", total_fill(CellStyle::default()));
    for c in 1..8 {
        let col_ch = (b'A' + c as u8) as char;
        s.set_cell(c, 6, format!("=SUM({col_ch}2:{col_ch}6)"), total_fill(CellStyle { align: HAlign::Center, format: NumberFormat::Integer, ..CellStyle::default() }));
    }
    s.set_cell(8, 6, "=SUM(I2:I6)", total_fill(int_style(true)));
    s.set_cell(9, 6, "=SUM(J2:J6)", total_fill(int_style(true)));
    s.set_cell(10, 6, "=IF(J7>0, I7/J7, 0)", total_fill(percent_style(true)));

    s.charts = vec![ChartSpec {
        title: "Weekly Completion %".into(),
        kind: ChartKind::HorizontalBar,
        label_col: 0,
        value_col: 8,
        value_col_2: None,
        series_names: None,
        start_row: 1,
        end_row: 5,
        color: 0x0F8B8D,
    }];

    s.recalc();
    s
}

fn project_tracker(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Project Tracker", "Just now");
    s.col_widths = vec![176.0, 96.0, 84.0, 82.0, 82.0, 86.0, 102.0, 92.0, 92.0, 92.0, 92.0, 92.0];

    s.set_cell(0, 0, "Task", header_style(HAlign::Left));
    s.set_cell(1, 0, "Owner", header_style(HAlign::Left));
    s.set_cell(2, 0, "Priority", header_style(HAlign::Center));
    s.set_cell(3, 0, "Est. Hrs", header_style(HAlign::Right));
    s.set_cell(4, 0, "Actual", header_style(HAlign::Right));
    s.set_cell(5, 0, "Variance", header_style(HAlign::Right));
    s.set_cell(6, 0, "Status", header_style(HAlign::Center));

    let tasks: &[(&str, &str, &str, &str, &str, &str, u32)] = &[
        ("Landing page refresh", "Maya", "High", "12", "10", "Done", 0xD9F0DC),
        ("Onboarding flow", "Leo", "High", "16", "14", "In Progress", 0xDCE7FA),
        ("Formula audit", "Sam", "Medium", "8", "9", "In Progress", 0xDCE7FA),
        ("Dark mode polish", "Maya", "Low", "10", "0", "Queued", 0xFDF2C6),
        ("App icon & bundle", "Warren", "Medium", "4", "4", "Done", 0xD9F0DC),
    ];

    for (i, (task, owner, prio, est, act, status, fill)) in tasks.iter().enumerate() {
        let r = i + 1;
        let rn = r + 1;
        s.set_cell(0, r, *task, CellStyle::default());
        s.set_cell(1, r, *owner, CellStyle::default());
        s.set_cell(2, r, *prio, CellStyle { align: HAlign::Center, ..CellStyle::default() });
        s.set_cell(3, r, *est, int_style(false));
        s.set_cell(4, r, *act, int_style(false));
        s.set_cell(5, r, format!("=D{rn}-E{rn}"), int_style(false));
        s.set_cell(6, r, *status, status_style(*fill));
    }

    s.set_cell(0, 6, "Total Hours", total_fill(CellStyle::default()));
    s.set_cell(1, 6, "", total_fill(CellStyle::default()));
    s.set_cell(2, 6, "", total_fill(CellStyle::default()));
    s.set_cell(3, 6, "=SUM(D2:D6)", total_fill(int_style(true)));
    s.set_cell(4, 6, "=SUM(E2:E6)", total_fill(int_style(true)));
    s.set_cell(5, 6, "=SUM(F2:F6)", total_fill(int_style(true)));
    s.set_cell(6, 6, "", total_fill(CellStyle::default()));

    s.charts = vec![ChartSpec {
        title: "Estimated Hours by Task".into(),
        kind: ChartKind::Bar,
        label_col: 0,
        value_col: 3,
        value_col_2: None,
        series_names: None,
        start_row: 1,
        end_row: 5,
        color: 0x3B73C6,
    }];

    s.recalc();
    s
}

fn fitness_macros(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Fitness & Macros", "Just now");
    s.col_widths = vec![164.0, 92.0, 86.0, 86.0, 80.0, 94.0, 92.0, 92.0, 92.0, 92.0, 92.0, 92.0];

    s.set_cell(0, 0, "Meal", header_style(HAlign::Left));
    s.set_cell(1, 0, "Calories", header_style(HAlign::Right));
    s.set_cell(2, 0, "Protein (g)", header_style(HAlign::Right));
    s.set_cell(3, 0, "Carbs (g)", header_style(HAlign::Right));
    s.set_cell(4, 0, "Fat (g)", header_style(HAlign::Right));
    s.set_cell(5, 0, "% of Goal", header_style(HAlign::Right));

    let meals: &[(&str, &str, &str, &str, &str)] = &[
        ("Greek Yogurt Bowl", "380", "28", "42", "11"),
        ("Chicken Grain Salad", "620", "46", "54", "22"),
        ("Apple & Almond Butter", "270", "7", "26", "16"),
        ("Salmon, Rice & Greens", "690", "44", "62", "28"),
    ];

    for (i, (meal, cal, p, c, f)) in meals.iter().enumerate() {
        let r = i + 1;
        let rn = r + 1;
        s.set_cell(0, r, *meal, CellStyle::default());
        s.set_cell(1, r, *cal, int_style(false));
        s.set_cell(2, r, *p, int_style(false));
        s.set_cell(3, r, *c, int_style(false));
        s.set_cell(4, r, *f, int_style(false));
        s.set_cell(5, r, format!("=B{rn}/$B$7"), percent_style(false));
    }

    s.set_cell(0, 5, "Daily Total", total_fill(CellStyle::default()));
    s.set_cell(1, 5, "=SUM(B2:B5)", total_fill(int_style(true)));
    s.set_cell(2, 5, "=SUM(C2:C5)", total_fill(int_style(true)));
    s.set_cell(3, 5, "=SUM(D2:D5)", total_fill(int_style(true)));
    s.set_cell(4, 5, "=SUM(E2:E5)", total_fill(int_style(true)));
    s.set_cell(5, 5, "=B6/B7", total_fill(percent_style(true)));

    s.set_cell(0, 6, "Daily Goal", CellStyle { fill_color: Some(0xFDF2C6), ..CellStyle::default() });
    s.set_cell(1, 6, "2100", CellStyle { fill_color: Some(0xFDF2C6), ..int_style(true) });
    s.set_cell(2, 6, "140", CellStyle { fill_color: Some(0xFDF2C6), ..int_style(false) });
    s.set_cell(3, 6, "210", CellStyle { fill_color: Some(0xFDF2C6), ..int_style(false) });
    s.set_cell(4, 6, "75", CellStyle { fill_color: Some(0xFDF2C6), ..int_style(false) });
    s.set_cell(5, 6, "1", CellStyle { fill_color: Some(0xFDF2C6), ..percent_style(false) });

    s.charts = vec![
        ChartSpec {
            title: "Calories by Meal".into(),
            kind: ChartKind::Bar,
            label_col: 0,
            value_col: 1,
            value_col_2: None,
            series_names: None,
            start_row: 1,
            end_row: 4,
            color: 0xC48A1D,
        },
        ChartSpec {
            title: "Calorie Breakdown".into(),
            kind: ChartKind::Breakdown,
            label_col: 0,
            value_col: 1,
            value_col_2: None,
            series_names: None,
            start_row: 1,
            end_row: 4,
            color: 0xC48A1D,
        },
    ];

    s.recalc();
    s
}

pub fn checkbook_register(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Checkbook Register", "Just now");
    s.col_widths = vec![88.0, 58.0, 168.0, 84.0, 68.0, 88.0, 86.0, 96.0, 86.0, 86.0, 86.0, 86.0];

    s.set_cell(0, 0, "Date", header_style(HAlign::Left));
    s.set_cell(1, 0, "Check #", header_style(HAlign::Center));
    s.set_cell(2, 0, "Payee / Description", header_style(HAlign::Left));
    s.set_cell(3, 0, "Category", header_style(HAlign::Center));
    s.set_cell(4, 0, "Status", header_style(HAlign::Center));
    s.set_cell(5, 0, "Payment (-)", header_style(HAlign::Right));
    s.set_cell(6, 0, "Deposit (+)", header_style(HAlign::Right));
    s.set_cell(7, 0, "Balance", header_style(HAlign::Right));

    s.set_cell(0, 1, "2026-12-01", CellStyle::default());
    s.set_cell(2, 1, "Opening Balance", CellStyle { bold: true, ..CellStyle::default() });
    s.set_cell(3, 1, "Opening", status_style(0xF1F3F1));
    s.set_cell(4, 1, "Cleared", status_style(0xD9F0DC));
    s.set_cell(6, 1, "4250.00", currency_style(false));
    s.set_cell(7, 1, "=G2-F2", currency_style(true));

    let txns: &[(&str, &str, &str, &str, u32, &str, &str, &str)] = &[
        ("2026-12-01", "1042", "Oakwood Apartments", "Housing", 0xDCE7FA, "Cleared", "1850.00", ""),
        ("2026-12-05", "", "Direct Deposit - Payroll", "Income", 0xD9F0DC, "Cleared", "", "2650.00"),
        ("2026-12-08", "", "Trader Joe's", "Groceries", 0xD9F0DC, "Cleared", "118.45", ""),
        ("2026-12-12", "", "Pacific Electric", "Utilities", 0xECE7FB, "Cleared", "94.20", ""),
        ("2026-12-16", "", "Cornerstone Coffee", "Dining", 0xFDF2C6, "Pending", "14.80", ""),
    ];

    for (i, (date, chk, payee, cat, cat_fill, status, pay, dep)) in txns.iter().enumerate() {
        let r = i + 2;
        let rn = r + 1;
        let prev = r;
        s.set_cell(0, r, *date, CellStyle::default());
        if !chk.is_empty() {
            s.set_cell(1, r, *chk, CellStyle { align: HAlign::Center, ..CellStyle::default() });
        }
        s.set_cell(2, r, *payee, CellStyle::default());
        s.set_cell(3, r, *cat, status_style(*cat_fill));
        let st_fill = if *status == "Cleared" { 0xD9F0DC } else { 0xFDF2C6 };
        s.set_cell(4, r, *status, status_style(st_fill));
        if !pay.is_empty() {
            s.set_cell(5, r, *pay, currency_style(false));
        }
        if !dep.is_empty() {
            s.set_cell(6, r, *dep, currency_style(false));
        }
        s.set_cell(7, r, format!("=H{prev}-F{rn}+G{rn}"), currency_style(true));
    }

    s.charts = vec![ChartSpec {
        title: "Running Balance".into(),
        kind: ChartKind::Line,
        label_col: 0,
        value_col: 7,
        value_col_2: None,
        series_names: None,
        start_row: 1,
        end_row: 6,
        color: 0x2E7D4F,
    }];

    s.recalc();
    s
}

pub fn biweekly_budget(id: u64) -> Sheet {
    let mut s = Sheet::new(id, "Biweekly Budget", "Just now");
    s.col_widths = vec![148.0, 96.0, 96.0, 96.0, 28.0, 148.0, 96.0, 96.0, 96.0, 80.0, 80.0, 80.0];

    let blue_hdr = |align: HAlign| CellStyle {
        bold: true,
        italic: false,
        align,
        format: NumberFormat::Automatic,
        text_color: Some(0xFFFFFF),
        fill_color: Some(0x2B8AE2),
        ..CellStyle::default()
    };
    let cream_text = CellStyle { fill_color: Some(0xFFFBE6), ..CellStyle::default() };
    let cream_curr = |neg: bool| CellStyle {
        align: HAlign::Right,
        format: NumberFormat::Currency,
        text_color: if neg { Some(0xD92D20) } else { None },
        fill_color: Some(0xFFFBE6),
        ..CellStyle::default()
    };
    let tot_text = CellStyle { bold: true, fill_color: Some(0xE9ECEF), ..CellStyle::default() };
    let tot_curr = |neg: bool| CellStyle {
        bold: true,
        align: HAlign::Right,
        format: NumberFormat::Currency,
        text_color: if neg { Some(0xD92D20) } else { None },
        fill_color: Some(0xE9ECEF),
        ..CellStyle::default()
    };

    // Table 1: Summary 1st Paycheck (cols A..D)
    s.set_cell(0, 0, "Summary 1st Paycheck", CellStyle { bold: true, ..CellStyle::default() });
    s.set_cell(0, 1, "Category", blue_hdr(HAlign::Left));
    s.set_cell(1, 1, "Budget", blue_hdr(HAlign::Right));
    s.set_cell(2, 1, "Actual", blue_hdr(HAlign::Right));
    s.set_cell(3, 1, "Difference", blue_hdr(HAlign::Right));

    let p1: &[(&str, f64, f64)] = &[
        ("Shellpointe Mortgage", 555.00, 553.87),
        ("PG&E", 250.00, 245.83),
        ("Jeep Payment", 0.00, 34.00),
        ("Tesla Payment", 570.00, 565.25),
        ("Panda", 250.00, 32.00),
        ("Doctor", 0.00, 89.00),
        ("Medicine", 0.00, 49.50),
        ("MCDONALDS", 0.00, 3.05),
        ("Insurance", 210.00, 207.32),
        ("disney2", 4.99, 4.99),
        ("Walmart", 0.00, 65.85),
        ("Other", -1800.00, -1854.88),
    ];

    for (i, (cat, bud, act)) in p1.iter().enumerate() {
        let r = i + 2;
        let rn = r + 1;
        s.set_cell(0, r, *cat, cream_text);
        s.set_cell(1, r, format!("{bud:.2}"), cream_curr(*bud < 0.0));
        s.set_cell(2, r, format!("{act:.2}"), cream_curr(*act < 0.0));
        let diff = bud - act;
        s.set_cell(3, r, format!("=B{rn}-C{rn}"), cream_curr(diff < -0.004));
    }

    s.set_cell(0, 14, "Total", tot_text);
    s.set_cell(1, 14, "=SUM(B3:B14)", tot_curr(false));
    s.set_cell(2, 14, "=SUM(C3:C14)", tot_curr(true));
    s.set_cell(3, 14, "=SUM(D3:D14)", tot_curr(false));

    // Table 2: Summary 2nd Paycheck (cols F..I)
    s.set_cell(5, 0, "Summary 2nd Paycheck", CellStyle { bold: true, ..CellStyle::default() });
    s.set_cell(5, 1, "Category", blue_hdr(HAlign::Left));
    s.set_cell(6, 1, "Budget", blue_hdr(HAlign::Right));
    s.set_cell(7, 1, "Actual", blue_hdr(HAlign::Right));
    s.set_cell(8, 1, "Difference", blue_hdr(HAlign::Right));

    let p2: &[(&str, f64, f64)] = &[
        ("Freedom Mortgage", 1200.00, 1200.00),
        ("Synchrony Bank", 95.84, 115.00),
        ("Capitol One", 0.00, 0.00),
        ("Overages", 0.00, 230.52),
        ("Chase", 0.00, 35.00),
        ("Tesla", 0.00, 0.00),
        ("Venmo", 0.00, 0.00),
        ("MCDONALDS", 0.00, 0.00),
        ("Atlas", 0.00, 0.00),
        ("disney2", 5.00, 0.00),
        ("LiveMROPlus", 0.00, 0.00),
        ("Paycheck", -1900.03, -1850.85),
    ];

    for (i, (cat, bud, act)) in p2.iter().enumerate() {
        let r = i + 2;
        let rn = r + 1;
        s.set_cell(5, r, *cat, cream_text);
        s.set_cell(6, r, format!("{bud:.2}"), cream_curr(*bud < 0.0));
        s.set_cell(7, r, format!("{act:.2}"), cream_curr(*act < 0.0));
        let diff = bud - act;
        s.set_cell(8, r, format!("=G{rn}-H{rn}"), cream_curr(diff < -0.004));
    }

    s.set_cell(5, 14, "Total", tot_text);
    s.set_cell(6, 14, "=SUM(G3:G14)", tot_curr(true));
    s.set_cell(7, 14, "=SUM(H3:H14)", tot_curr(true));
    s.set_cell(8, 14, "=SUM(I3:I14)", tot_curr(true));

    s.charts = vec![
        ChartSpec {
            title: "Actual Summary (1st)".into(),
            kind: ChartKind::Donut,
            label_col: 0,
            value_col: 2,
            value_col_2: None,
            series_names: None,
            start_row: 2,
            end_row: 13,
            color: 0xD43188,
        },
        ChartSpec {
            title: "Budget vs. Actual (1st)".into(),
            kind: ChartKind::GroupedBar,
            label_col: 0,
            value_col: 1,
            value_col_2: Some(2),
            series_names: Some(("Budget".into(), "Actual".into())),
            start_row: 2,
            end_row: 13,
            color: 0x0095FF,
        },
    ];

    s.recalc();
    s
}
