use rune::Icon;

pub static SIDEBAR: Icon = Icon {
    name: "ns-sidebar",
    view: 24.0,
    body: r#"<rect x="3" y="4" width="18" height="16" rx="3" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="9" y1="4" x2="9" y2="20" stroke="currentColor" stroke-width="1.6"/>"#,
};

pub static COMPOSE: Icon = Icon {
    name: "ns-compose",
    view: 24.0,
    body: r#"<path d="M12 5H6a2 2 0 0 0-2 2v11a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2v-6" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M18.5 3.5a2.1 2.1 0 0 1 3 3L12 16l-4 1 1-4Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static SEARCH: Icon = Icon {
    name: "ns-search",
    view: 24.0,
    body: r#"<circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="m20 20-4.2-4.2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub static CHEVRON_DOWN: Icon = Icon {
    name: "ns-chevron-down",
    view: 24.0,
    body: r#"<path d="m6 9 6 6 6-6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static FILL_BUCKET: Icon = Icon {
    name: "ns-fill",
    view: 24.0,
    body: r#"<path d="M14.5 5.5 7 13l4 4 7.5-7.5-4-4Z" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M10.5 4 14.5 8" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><path d="M5 17.5s1.8-2.2 2.2-2.2c.6 0 1.4 1.3 1.4 2.1a1.6 1.6 0 0 1-3.2 0Z" fill="currentColor"/><line x1="4" y1="20.5" x2="20" y2="20.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
};

pub static ALIGN_LEFT: Icon = Icon {
    name: "ns-align-left",
    view: 24.0,
    body: r#"<line x1="4" y1="6" x2="20" y2="6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="4" y1="12" x2="14" y2="12" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="4" y1="18" x2="17" y2="18" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static ALIGN_CENTER: Icon = Icon {
    name: "ns-align-center",
    view: 24.0,
    body: r#"<line x1="4" y1="6" x2="20" y2="6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="7" y1="12" x2="17" y2="12" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="5" y1="18" x2="19" y2="18" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static ALIGN_RIGHT: Icon = Icon {
    name: "ns-align-right",
    view: 24.0,
    body: r#"<line x1="4" y1="6" x2="20" y2="6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="10" y1="12" x2="20" y2="12" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="7" y1="18" x2="20" y2="18" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static SIGMA: Icon = Icon {
    name: "ns-sigma",
    view: 24.0,
    body: r#"<path d="M18 5H7l6 7-6 7h11" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static MORE_CIRCLE: Icon = Icon {
    name: "ns-more",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.5"/><circle cx="8" cy="12" r="1.2" fill="currentColor"/><circle cx="12" cy="12" r="1.2" fill="currentColor"/><circle cx="16" cy="12" r="1.2" fill="currentColor"/>"#,
};

pub static CLOSE: Icon = Icon {
    name: "ns-close",
    view: 24.0,
    body: r#"<path d="M6 6l12 12M18 6 6 18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub static FOLDER: Icon = Icon {
    name: "ns-folder",
    view: 24.0,
    body: r#"<path d="M3.5 7.5A2.5 2.5 0 0 1 6 5h3.6a2 2 0 0 1 1.5.7l1.2 1.4a1 1 0 0 0 .8.4H18a2.5 2.5 0 0 1 2.5 2.5v6.5A2.5 2.5 0 0 1 18 19H6a2.5 2.5 0 0 1-2.5-2.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/>"#,
};

pub static FOLDER_SMART: Icon = Icon {
    name: "ns-folder-smart",
    view: 24.0,
    body: r#"<path d="M3.5 7.5A2.5 2.5 0 0 1 6 5h3.6a2 2 0 0 1 1.5.7l1.2 1.4a1 1 0 0 0 .8.4H18a2.5 2.5 0 0 1 2.5 2.5v6.5A2.5 2.5 0 0 1 18 19H6a2.5 2.5 0 0 1-2.5-2.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><circle cx="12" cy="13" r="2.2" fill="none" stroke="currentColor" stroke-width="1.5"/>"#,
};

pub static FOLDER_PLUS: Icon = Icon {
    name: "ns-folder-plus",
    view: 24.0,
    body: r#"<path d="M3.5 7.5A2.5 2.5 0 0 1 6 5h3.6a2 2 0 0 1 1.5.7l1.2 1.4a1 1 0 0 0 .8.4H18a2.5 2.5 0 0 1 2.5 2.5v6.5A2.5 2.5 0 0 1 18 19H6a2.5 2.5 0 0 1-2.5-2.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><path d="M12 10.5v5M9.5 13h5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static ALL_SHEETS: Icon = Icon {
    name: "ns-all-sheets",
    view: 24.0,
    body: r#"<rect x="4" y="5" width="16" height="14" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="4" y1="10" x2="20" y2="10" stroke="currentColor" stroke-width="1.5"/><line x1="10" y1="10" x2="10" y2="19" stroke="currentColor" stroke-width="1.5"/>"#,
};

pub static CHECK: Icon = Icon {
    name: "ns-check",
    view: 24.0,
    body: r#"<path d="m5.5 12.5 4.2 4.2L18.5 7.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static TEMPLATES: Icon = Icon {
    name: "ns-templates",
    view: 24.0,
    body: r#"<rect x="3.5" y="3.5" width="7" height="7" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.6"/><rect x="13.5" y="3.5" width="7" height="7" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.6"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.6"/><rect x="13.5" y="13.5" width="7" height="7" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.6"/>"#,
};

pub static WALLET: Icon = Icon {
    name: "ns-wallet",
    view: 24.0,
    body: r#"<rect x="3" y="6" width="18" height="13" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="M16 12.5h5" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><circle cx="16.5" cy="12.5" r="1" fill="currentColor"/>"#,
};

pub static TARGET: Icon = Icon {
    name: "ns-target",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.6"/><circle cx="12" cy="12" r="4.5" fill="none" stroke="currentColor" stroke-width="1.5"/><circle cx="12" cy="12" r="1.4" fill="currentColor"/>"#,
};

pub static CHART_UP: Icon = Icon {
    name: "ns-chart-up",
    view: 24.0,
    body: r#"<path d="M4 19h16" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><path d="m5 15 4.5-4.5 3.5 3L19 7" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M15 7h4v4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static RECIPE: Icon = Icon {
    name: "ns-recipe",
    view: 24.0,
    body: r#"<path d="M6 4v6a3 3 0 0 0 6 0V4M9 4v16M16.5 4v16M16.5 4c2.2 1.2 2.5 5 0 7" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static BAR_CHART: Icon = Icon {
    name: "ns-bar-chart",
    view: 24.0,
    body: r#"<line x1="4" y1="20" x2="20" y2="20" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><rect x="5.5" y="11" width="3.5" height="9" rx="1" fill="currentColor"/><rect x="10.25" y="6" width="3.5" height="14" rx="1" fill="currentColor"/><rect x="15" y="13.5" width="3.5" height="6.5" rx="1" fill="currentColor"/>"#,
};

pub static PLANE: Icon = Icon {
    name: "ns-plane",
    view: 24.0,
    body: r#"<path d="m17.5 19-4.5-6-5 5v2l-1.5-1-1-1.5H7l5-5-6-4.5L7.5 6l6.5 2.5L18 4.5a1.5 1.5 0 0 1 2 2l-4 4L18.5 17Z" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#,
};

pub static CARD: Icon = Icon {
    name: "ns-card",
    view: 24.0,
    body: r#"<rect x="3" y="5.5" width="18" height="13" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="3" y1="10" x2="21" y2="10" stroke="currentColor" stroke-width="1.6"/><line x1="6.5" y1="15" x2="11" y2="15" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static REPEAT: Icon = Icon {
    name: "ns-repeat",
    view: 24.0,
    body: r#"<path d="M17 2l4 4-4 4M3 11V9a3 3 0 0 1 3-3h15M7 22l-4-4 4-4M21 13v2a3 3 0 0 1-3 3H3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static DOC_TEXT: Icon = Icon {
    name: "ns-doc-text",
    view: 24.0,
    body: r#"<path d="M6 3.5h8l4 4V20a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 5 20V5a1.5 1.5 0 0 1 1-1.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><line x1="8.5" y1="12" x2="15.5" y2="12" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><line x1="8.5" y1="16" x2="13.5" y2="16" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
};

pub static CHECK_CIRCLE: Icon = Icon {
    name: "ns-check-circle",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="m8.5 12 2.4 2.4 4.8-4.8" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static KANBAN: Icon = Icon {
    name: "ns-kanban",
    view: 24.0,
    body: r#"<rect x="4" y="4" width="4.5" height="16" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="9.75" y="4" width="4.5" height="11" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="15.5" y="4" width="4.5" height="14" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/>"#,
};

pub static FLAME: Icon = Icon {
    name: "ns-flame",
    view: 24.0,
    body: r#"<path d="M12 3.5c2.2 2.8 5.5 5.4 5.5 9.8a5.5 5.5 0 0 1-11 0c0-2.6 1.5-4.8 3-6.5.1 1.7 1.1 2.5 1.8 2.5 0-2.1.2-3.9.7-5.8Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/>"#,
};

pub static SCALE: Icon = Icon {
    name: "ns-scale",
    view: 24.0,
    body: r#"<line x1="12" y1="4" x2="12" y2="20" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><line x1="6" y1="20" x2="18" y2="20" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><line x1="5" y1="7" x2="19" y2="7" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><path d="m5 7-2 6h4ZM19 7l-2 6h4Z" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#,
};

pub static CLOUD: Icon = Icon {
    name: "ns-cloud",
    view: 24.0,
    body: r#"<path d="M6.8 18.5h10.7a4 4 0 0 0 .6-7.95A5.5 5.5 0 0 0 7.4 9.1 3.9 3.9 0 0 0 6.8 18.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/>"#,
};
