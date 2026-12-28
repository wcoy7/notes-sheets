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

pub static ALIGN_TOP: Icon = Icon {
    name: "ns-align-top",
    view: 24.0,
    body: r#"<line x1="4" y1="5" x2="20" y2="5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="6" y1="9" x2="18" y2="9" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="8" y1="13" x2="16" y2="13" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static ALIGN_MIDDLE: Icon = Icon {
    name: "ns-align-middle",
    view: 24.0,
    body: r#"<line x1="4" y1="8" x2="20" y2="8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="6" y1="12" x2="18" y2="12" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="4" y1="16" x2="20" y2="16" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static ALIGN_BOTTOM: Icon = Icon {
    name: "ns-align-bottom",
    view: 24.0,
    body: r#"<line x1="8" y1="11" x2="16" y2="11" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="6" y1="15" x2="18" y2="15" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="4" y1="19" x2="20" y2="19" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static COLUMNS: Icon = Icon {
    name: "ns-columns",
    view: 24.0,
    body: r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="9" y1="4" x2="9" y2="20" stroke="currentColor" stroke-width="1.5"/><line x1="15" y1="4" x2="15" y2="20" stroke="currentColor" stroke-width="1.5"/>"#,
};

pub static COND_FMT: Icon = Icon {
    name: "ns-cond-fmt",
    view: 24.0,
    body: r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="6" y="7" width="10" height="2.6" rx="1" fill="currentColor"/><rect x="6" y="11" width="6" height="2.6" rx="1" fill="currentColor" opacity="0.65"/><rect x="6" y="15" width="12" height="2.6" rx="1" fill="currentColor" opacity="0.4"/>"#,
};

pub static PRINT: Icon = Icon {
    name: "ns-print",
    view: 24.0,
    body: r#"<path d="M7 9V4h10v5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><rect x="4" y="9" width="16" height="8" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="7" y="14" width="10" height="6" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/>"#,
};

pub static PAGE_SETUP: Icon = Icon {
    name: "ns-page-setup",
    view: 24.0,
    body: r#"<rect x="5" y="3" width="14" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/><line x1="8" y1="8" x2="16" y2="8" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/><line x1="12" y1="3" x2="12" y2="21" stroke="currentColor" stroke-width="1.2" stroke-dasharray="2 2"/><line x1="5" y1="13" x2="19" y2="13" stroke="currentColor" stroke-width="1.2" stroke-dasharray="2 2"/>"#,
};

pub static SUMMARY_ROW: Icon = Icon {
    name: "ns-summary-row",
    view: 24.0,
    body: r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/><line x1="3" y1="14.5" x2="21" y2="14.5" stroke="currentColor" stroke-width="1.5"/><path d="M14 16.5h-4l2 1.25-2 1.25h4" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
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

pub static SAVE: Icon = Icon {
    name: "ns-save",
    view: 24.0,
    body: r#"<path d="M5 4.5h11.5L20 8v11.5a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 19.5V6a1.5 1.5 0 0 1 1-1.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><path d="M8 4.5v4.5h7V4.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><rect x="7.5" y="13.5" width="9" height="7" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/>"#,
};

pub static UNDO: Icon = Icon {
    name: "ns-undo",
    view: 24.0,
    body: r#"<path d="M9 8H4.5V3.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 8a8 8 0 1 1-1 7" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static REDO: Icon = Icon {
    name: "ns-redo",
    view: 24.0,
    body: r#"<path d="M15 8h4.5V3.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M19 8a8 8 0 1 0 1 7" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static CUT: Icon = Icon {
    name: "ns-cut",
    view: 24.0,
    body: r#"<circle cx="6.5" cy="6.5" r="2.5" fill="none" stroke="currentColor" stroke-width="1.6"/><circle cx="6.5" cy="17.5" r="2.5" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="M20 5 8.5 16M20 19 8.5 8" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static COPY: Icon = Icon {
    name: "ns-copy",
    view: 24.0,
    body: r#"<rect x="9" y="9" width="11" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="M5 15V6a2 2 0 0 1 2-2h9" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static PASTE: Icon = Icon {
    name: "ns-paste",
    view: 24.0,
    body: r#"<rect x="5" y="5" width="14" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><rect x="8.5" y="2.8" width="7" height="4" rx="1" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="8.5" y1="12" x2="15.5" y2="12" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><line x1="8.5" y1="16" x2="13.5" y2="16" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
};

pub static ERASER: Icon = Icon {
    name: "ns-eraser",
    view: 24.0,
    body: r#"<path d="m7 20 11.5-11.5a2 2 0 0 0 0-2.8l-2.2-2.2a2 2 0 0 0-2.8 0L3.5 13.5a2 2 0 0 0 0 2.8L7 20Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><line x1="7" y1="20" x2="20" y2="20" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><line x1="8.5" y1="8.5" x2="15.5" y2="15.5" stroke="currentColor" stroke-width="1.4"/>"#,
};

pub static ROW_INSERT: Icon = Icon {
    name: "ns-row-insert",
    view: 24.0,
    body: r#"<rect x="3.5" y="4" width="17" height="5" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="3.5" y="15" width="17" height="5" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M12 10.2v3.6M10.2 12h3.6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static ROW_DELETE: Icon = Icon {
    name: "ns-row-delete",
    view: 24.0,
    body: r#"<rect x="3.5" y="4" width="17" height="5" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="3.5" y="15" width="17" height="5" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M10 12h4" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub static COL_INSERT: Icon = Icon {
    name: "ns-col-insert",
    view: 24.0,
    body: r#"<rect x="4" y="3.5" width="5" height="17" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="15" y="3.5" width="5" height="17" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M12 10.2v3.6M10.2 12h3.6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static COL_DELETE: Icon = Icon {
    name: "ns-col-delete",
    view: 24.0,
    body: r#"<rect x="4" y="3.5" width="5" height="17" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="15" y="3.5" width="5" height="17" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M10 12h4" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub static PLUS: Icon = Icon {
    name: "ns-plus",
    view: 24.0,
    body: r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
};

pub static MINUS: Icon = Icon {
    name: "ns-minus",
    view: 24.0,
    body: r#"<path d="M5 12h14" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
};

pub static CHEVRON_UP: Icon = Icon {
    name: "ns-chevron-up",
    view: 24.0,
    body: r#"<path d="m6 15 6-6 6 6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static RIBBON_MODE: Icon = Icon {
    name: "ns-ribbon-mode",
    view: 24.0,
    body: r#"<rect x="3" y="4" width="18" height="16" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="3" y1="9.5" x2="21" y2="9.5" stroke="currentColor" stroke-width="1.6"/><line x1="3" y1="13" x2="21" y2="13" stroke="currentColor" stroke-width="1.2" stroke-dasharray="2 2"/>"#,
};

pub static DOWNLOAD: Icon = Icon {
    name: "ns-download",
    view: 24.0,
    body: r#"<path d="M12 4v11m0 0-4-4m4 4 4-4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M4.5 16.5v2a1.5 1.5 0 0 0 1.5 1.5h12a1.5 1.5 0 0 0 1.5-1.5v-2" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static UPLOAD: Icon = Icon {
    name: "ns-upload",
    view: 24.0,
    body: r#"<path d="M12 15V4m0 0-4 4m4-4 4 4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M4.5 16.5v2a1.5 1.5 0 0 0 1.5 1.5h12a1.5 1.5 0 0 0 1.5-1.5v-2" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static TRASH: Icon = Icon {
    name: "ns-trash",
    view: 24.0,
    body: r#"<path d="M4.5 7h15M9.5 4h5M7 7l1 12.5a1.5 1.5 0 0 0 1.5 1.5h5a1.5 1.5 0 0 0 1.5-1.5L17 7" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

#[allow(dead_code)]
pub static STYLES: Icon = Icon {
    name: "ns-styles",
    view: 24.0,
    body: r#"<path d="M5 19 9.5 5h1.5L15.5 19M7 14h6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M16.5 19c2 0 3.2-1 3.2-2.6 0-1.5-1.1-2.4-2.8-2.4" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
};

pub static REFRESH: Icon = Icon {
    name: "ns-refresh",
    view: 24.0,
    body: r#"<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3L20 9.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M20 4.5v5h-5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CALENDAR: Icon = Icon {
    name: "ns-calendar",
    view: 24.0,
    body: r#"<rect x="3.5" y="5" width="17" height="15.5" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="3.5" y1="10" x2="20.5" y2="10" stroke="currentColor" stroke-width="1.5"/><line x1="8" y1="3" x2="8" y2="7" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><line x1="16" y1="3" x2="16" y2="7" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static HASH: Icon = Icon {
    name: "ns-hash",
    view: 24.0,
    body: r#"<line x1="5" y1="9" x2="19" y2="9" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="5" y1="15" x2="19" y2="15" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="10" y1="4" x2="8.5" y2="20" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="15.5" y1="4" x2="14" y2="20" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static EYE_OFF: Icon = Icon {
    name: "ns-eye-off",
    view: 24.0,
    body: r#"<path d="M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><line x1="4" y1="4" x2="20" y2="20" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static GRID: Icon = Icon {
    name: "ns-grid",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="3.5" y1="9.5" x2="20.5" y2="9.5" stroke="currentColor" stroke-width="1.4"/><line x1="3.5" y1="14.5" x2="20.5" y2="14.5" stroke="currentColor" stroke-width="1.4"/><line x1="9.5" y1="4.5" x2="9.5" y2="19.5" stroke="currentColor" stroke-width="1.4"/><line x1="15" y1="4.5" x2="15" y2="19.5" stroke="currentColor" stroke-width="1.4"/>"#,
};

pub static LAYOUT_FULL: Icon = Icon {
    name: "ns-layout-full",
    view: 24.0,
    body: r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><rect x="3" y="4" width="18" height="7" rx="1.5" fill="currentColor" fill-opacity="0.2"/><line x1="3" y1="11" x2="21" y2="11" stroke="currentColor" stroke-width="1.6"/>"#,
};

pub static LAYOUT_ICONS: Icon = Icon {
    name: "ns-layout-icons",
    view: 24.0,
    body: r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="3" y1="8.5" x2="21" y2="8.5" stroke="currentColor" stroke-width="1.6"/><circle cx="7" cy="6.2" r="0.8" fill="currentColor"/><circle cx="11" cy="6.2" r="0.8" fill="currentColor"/><circle cx="15" cy="6.2" r="0.8" fill="currentColor"/>"#,
};

pub static CHEVRON_RIGHT: Icon = Icon {
    name: "ns-chevron-right",
    view: 24.0,
    body: r#"<path d="m9 6 6 6-6 6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CHEVRON_LEFT: Icon = Icon {
    name: "ns-chevron-left",
    view: 24.0,
    body: r#"<path d="m15 6-6 6 6 6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static ARROW_UP: Icon = Icon {
    name: "ns-arrow-up",
    view: 24.0,
    body: r#"<path d="M12 19V5m0 0-5 5m5-5 5 5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static ARROW_DOWN: Icon = Icon {
    name: "ns-arrow-down",
    view: 24.0,
    body: r#"<path d="M12 5v14m0 0-5-5m5 5 5-5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static SORT_ASC: Icon = Icon {
    name: "ns-sort-asc",
    view: 24.0,
    body: r#"<path d="M7 19V5m0 0-3.5 3.5M7 5l3.5 3.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><line x1="13.5" y1="7" x2="17" y2="7" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="13.5" y1="12" x2="19" y2="12" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="13.5" y1="17" x2="21" y2="17" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static SORT_DESC: Icon = Icon {
    name: "ns-sort-desc",
    view: 24.0,
    body: r#"<path d="M7 5v14m0 0-3.5-3.5M7 19l3.5-3.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><line x1="13.5" y1="7" x2="21" y2="7" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="13.5" y1="12" x2="19" y2="12" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><line x1="13.5" y1="17" x2="17" y2="17" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static FILTER: Icon = Icon {
    name: "ns-filter",
    view: 24.0,
    body: r#"<path d="M4 5.5h16l-6.2 7.2v5.8l-3.6-2v-3.8L4 5.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/>"#,
};

pub static FILTER_OFF: Icon = Icon {
    name: "ns-filter-off",
    view: 24.0,
    body: r#"<path d="M4 5.5h16l-5.2 6m-2.6 3v4l-2-1.2v-4.6L4 5.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><line x1="4" y1="20" x2="20" y2="4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static DEDUPE: Icon = Icon {
    name: "ns-dedupe",
    view: 24.0,
    body: r#"<rect x="4" y="4.5" width="16" height="4" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="4" y="10.2" width="16" height="4" rx="1" fill="currentColor" fill-opacity="0.18" stroke="currentColor" stroke-width="1.5"/><line x1="2.5" y1="12.2" x2="21.5" y2="12.2" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><rect x="4" y="16" width="16" height="4" rx="1" fill="none" stroke="currentColor" stroke-width="1.5"/>"#,
};

pub static SPLIT_COLS: Icon = Icon {
    name: "ns-split-cols",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="6.5" height="15" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="14" y="4.5" width="6.5" height="15" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M10.5 12h3m0 0-1.5-2m1.5 2-1.5 2" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static FILL_DOWN: Icon = Icon {
    name: "ns-fill-down",
    view: 24.0,
    body: r#"<rect x="4" y="3.5" width="16" height="5" rx="1.2" fill="currentColor" fill-opacity="0.2" stroke="currentColor" stroke-width="1.5"/><path d="M12 10.5v9m0 0-3.5-3.5m3.5 3.5 3.5-3.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static SHIELD_CHECK: Icon = Icon {
    name: "ns-shield-check",
    view: 24.0,
    body: r#"<path d="M12 3.5 5 6.5v5.2c0 4.3 2.9 7.8 7 9.1 4.1-1.3 7-4.8 7-9.1V6.5l-7-3Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><path d="m8.8 12.2 2.2 2.2 4.3-4.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static SPARK_TRIM: Icon = Icon {
    name: "ns-trim",
    view: 24.0,
    body: r#"<line x1="4" y1="5" x2="4" y2="19" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><line x1="20" y1="5" x2="20" y2="19" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><path d="M7.5 12h9M9.5 9.5 7 12l2.5 2.5M14.5 9.5 17 12l-2.5 2.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static SUBTOTAL: Icon = Icon {
    name: "ns-subtotal",
    view: 24.0,
    body: r#"<rect x="3.5" y="4" width="17" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/><line x1="3.5" y1="14.5" x2="20.5" y2="14.5" stroke="currentColor" stroke-width="1.5"/><line x1="7" y1="8.5" x2="17" y2="8.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><line x1="7" y1="11.5" x2="14" y2="11.5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/><line x1="11" y1="17.2" x2="17" y2="17.2" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub static FREEZE_HEADER: Icon = Icon {
    name: "ns-freeze-header",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="3.5" y="4.5" width="17" height="5" rx="1.5" fill="currentColor" fill-opacity="0.25"/><line x1="3.5" y1="9.5" x2="20.5" y2="9.5" stroke="currentColor" stroke-width="1.8"/>"#,
};

pub static CSV_FILE: Icon = Icon {
    name: "ns-csv-file",
    view: 24.0,
    body: r#"<path d="M6 3.5h8l4 4V20a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 5 20V5a1.5 1.5 0 0 1 1-1.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><path d="M8.5 13h7M8.5 16.5h7M12 11v7.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>"#,
};

pub static ZEBRA: Icon = Icon {
    name: "ns-zebra",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="3.5" y="8" width="17" height="3.5" fill="currentColor" fill-opacity="0.28"/><rect x="3.5" y="15" width="17" height="3.5" fill="currentColor" fill-opacity="0.28"/>"#,
};

pub static FREEZE_COL: Icon = Icon {
    name: "ns-freeze-col",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/><rect x="3.5" y="4.5" width="5.5" height="15" rx="1.5" fill="currentColor" fill-opacity="0.25"/><line x1="9" y1="4.5" x2="9" y2="19.5" stroke="currentColor" stroke-width="1.8"/>"#,
};

pub static AUTOFIT: Icon = Icon {
    name: "ns-autofit",
    view: 24.0,
    body: r#"<line x1="4" y1="5" x2="4" y2="19" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><line x1="20" y1="5" x2="20" y2="19" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><path d="M7.5 12h9M10 9l-3 3 3 3M14 9l3 3-3 3" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static GROUP_ROWS: Icon = Icon {
    name: "ns-group-rows",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="4" rx="1" fill="currentColor" fill-opacity="0.22" stroke="currentColor" stroke-width="1.4"/><line x1="6.5" y1="8.5" x2="6.5" y2="18.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><line x1="9.5" y1="12.5" x2="19" y2="12.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><line x1="9.5" y1="17" x2="17" y2="17" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#,
};

pub static PALETTE: Icon = Icon {
    name: "ns-palette",
    view: 24.0,
    body: r#"<path d="M12 3.5a8.5 8.5 0 0 0 0 17c1.4 0 2.3-1 2.3-2.2 0-.6-.2-1.1-.6-1.5-.4-.4-.6-.9-.6-1.4 0-1.1.9-2 2-2h2.3A3.6 3.6 0 0 0 21 9.8C21 6.3 17 3.5 12 3.5Z" fill="none" stroke="currentColor" stroke-width="1.5"/><circle cx="7.8" cy="11" r="1.2" fill="currentColor"/><circle cx="10.2" cy="7.4" r="1.2" fill="currentColor"/><circle cx="14.5" cy="7.4" r="1.2" fill="currentColor"/>"#,
};

pub static RADIAL: Icon = Icon {
    name: "ns-radial",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-dasharray="3.5 2.5"/><circle cx="12" cy="12" r="3" fill="currentColor" fill-opacity="0.25" stroke="currentColor" stroke-width="1.5"/><line x1="12" y1="3.5" x2="12" y2="8" stroke="currentColor" stroke-width="1.4"/><line x1="12" y1="16" x2="12" y2="20.5" stroke="currentColor" stroke-width="1.4"/><line x1="3.5" y1="12" x2="8" y2="12" stroke="currentColor" stroke-width="1.4"/><line x1="16" y1="12" x2="20.5" y2="12" stroke="currentColor" stroke-width="1.4"/>"#,
};

pub static KEYBOARD: Icon = Icon {
    name: "ns-keyboard",
    view: 24.0,
    body: r#"<rect x="2.5" y="5.5" width="19" height="13" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.5"/><circle cx="7" cy="10" r="0.9" fill="currentColor"/><circle cx="10.5" cy="10" r="0.9" fill="currentColor"/><circle cx="14" cy="10" r="0.9" fill="currentColor"/><circle cx="17.5" cy="10" r="0.9" fill="currentColor"/><line x1="7.5" y1="14.5" x2="16.5" y2="14.5" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};

pub static HELP_CIRCLE: Icon = Icon {
    name: "ns-help-circle",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M9.6 9.5a2.5 2.5 0 0 1 4.8.9c0 1.6-2.4 2.1-2.4 3.4" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/><circle cx="12" cy="16.9" r="0.95" fill="currentColor"/>"#,
};

pub static PLAY: Icon = Icon {
    name: "ns-play",
    view: 24.0,
    body: r#"<polygon points="6,4 20,12 6,20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#,
};

pub static SLIDES: Icon = Icon {
    name: "ns-slides",
    view: 24.0,
    body: r#"<rect x="3" y="4" width="18" height="12.5" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><line x1="12" y1="16.5" x2="12" y2="20" stroke="currentColor" stroke-width="1.6"/><line x1="8" y1="20" x2="16" y2="20" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>"#,
};
