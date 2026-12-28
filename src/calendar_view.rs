//! Calendar / Planner workspace and context-aware ribbon.

use super::*;
use crate::calendar::CalendarDoc;

const CAL_RIBBON_H: f32 = 86.0;

pub(super) fn calendar_pane(s: &AppState) -> El {
    let mut pane = col()
        .key("main-pane")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(c_canvas_bg())
        .child(qat_bar(s))
        .child(ribbon_tab_bar(s));

    if s.ribbon_mode != RibbonMode::Hidden {
        if s.active_tab_id == "file" {
            pane = pane.child(ribbon_full_body(s));
        } else {
            pane = pane.child(calendar_ribbon(s));
        }
    }

    let Some(cal) = s.workbook.active().calendar.as_ref() else {
        return pane;
    };

    let days_in_month = CalendarDoc::days_in_month(cal.year, cal.month);
    let first_wd = CalendarDoc::first_weekday(cal.year, cal.month);
    let weekdays = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

    let mut header_row = row().w_full().gap(6.0);
    for wd in weekdays {
        header_row = header_row.child(
            el()
                .grow(1.0)
                .h(24.0)
                .center()
                .child(
                    text(wd)
                        .font(ui_style(11.0, 700.0, false, false))
                        .color(c_text_muted()),
                ),
        );
    }

    let mut grid = col().grow(1.0).w_full().gap(6.0);
    let mut day_num: u32 = 1;
    let total_cells = first_wd + days_in_month as usize;
    let num_weeks = total_cells.div_ceil(7);

    for w in 0..num_weeks {
        let mut week_row = row().grow(1.0).w_full().gap(6.0);
        for d in 0..7 {
            let cell_idx = w * 7 + d;
            if cell_idx < first_wd || day_num > days_in_month {
                week_row = week_row.child(
                    el()
                        .grow(1.0)
                        .h_full()
                        .radius(8.0)
                        .fill(Color::TRANSPARENT),
                );
                continue;
            }
            let current_day = day_num;
            day_num += 1;
            let selected = cal.selected_day == current_day;
            let evs = cal.events_on(current_day);

            let mut cell = col()
                .key(format!("cal-day-{current_day}"))
                .grow(1.0)
                .h_full()
                .min_h(64.0)
                .padding(8.0)
                .gap(4.0)
                .radius(8.0)
                .fill(if selected { c_accent_pill() } else { c_ribbon_bg() })
                .border(1.0, if selected { c_accent_text() } else { c_border() })
                .hover(c_hover())
                .on_press(move |s: &mut AppState| s.calendar_select_day(current_day))
                .child(
                    text(format!("{current_day}"))
                        .font(ui_style(12.0, if selected { 700.0 } else { 550.0 }, false, true))
                        .color(if selected { c_accent_text() } else { c_text_primary() }),
                );

            for ev in evs.iter().take(2) {
                cell = cell.child(
                    el()
                        .w_full()
                        .px(4.0)
                        .py(2.0)
                        .radius(4.0)
                        .fill(c_canvas_bg())
                        .child(
                            text(if ev.done {
                                format!("✓ {}", ev.title)
                            } else {
                                ev.title.clone()
                            })
                            .font(ui_style(9.8, 500.0, false, false))
                            .color(if ev.done { c_text_muted() } else { c_text_primary() }),
                        ),
                );
            }
            if evs.len() > 2 {
                cell = cell.child(
                    text(format!("+{} more", evs.len() - 2))
                        .font(ui_style(9.5, 500.0, false, false))
                        .color(c_text_muted()),
                );
            }
            week_row = week_row.child(cell);
        }
        grid = grid.child(week_row);
    }

    let selected_date = cal.selected_date();
    let day_events = cal.events_on(cal.selected_day);
    let mut agenda_list = col().w_full().gap(6.0);
    if day_events.is_empty() {
        agenda_list = agenda_list.child(
            text("No events for this day.")
                .font(ui_style(11.5, 450.0, false, false))
                .color(c_text_muted()),
        );
    } else {
        for ev in day_events {
            let eid = ev.id;
            let label = if ev.time.is_empty() {
                ev.title.clone()
            } else {
                format!("{} · {}", ev.time, ev.title)
            };
            agenda_list = agenda_list.child(
                row()
                    .key(format!("cal-ev-{eid}"))
                    .w_full()
                    .padding(8.0)
                    .gap(6.0)
                    .items_center()
                    .justify_between()
                    .radius(6.0)
                    .fill(c_canvas_bg())
                    .border(1.0, c_border())
                    .child(
                        row()
                            .gap(6.0)
                            .items_center()
                            .grow(1.0)
                            .min_w(0.0)
                            .on_press(move |s: &mut AppState| s.calendar_toggle_event(eid))
                            .child(
                                text(if ev.done { "☑" } else { "☐" })
                                    .font(ui_style(13.0, 500.0, false, false))
                                    .color(c_accent_text()),
                            )
                            .child(
                                text(label)
                                    .font(ui_style(11.8, 500.0, false, false))
                                    .color(if ev.done { c_text_muted() } else { c_text_primary() }),
                            ),
                    )
                    .child(
                        el()
                            .key(format!("cal-del-{eid}"))
                            .px(6.0)
                            .h(20.0)
                            .center()
                            .radius(4.0)
                            .hover(c_hover())
                            .on_press(move |s: &mut AppState| s.calendar_delete_event(eid))
                            .child(text("×").font(ui_style(11.5, 650.0, false, false)).color(c_text_muted())),
                    ),
            );
        }
    }

    let agenda_panel = col()
        .w(240.0)
        .h_full()
        .padding(14.0)
        .gap(10.0)
        .radius(10.0)
        .fill(c_ribbon_bg())
        .border(1.0, c_border())
        .child(
            text(selected_date)
                .font(ui_style(13.0, 700.0, false, true))
                .color(c_text_primary()),
        )
        .child(agenda_list.scroll(ScrollSpec::default()).grow(1.0).w_full().min_h(0.0));

    let body = row()
        .key("calendar-body")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .padding(16.0)
        .gap(14.0)
        .child(
            col()
                .grow(1.0)
                .h_full()
                .gap(8.0)
                .child(header_row)
                .child(grid),
        )
        .child(agenda_panel);

    let backlinks = crate::links::backlinks_to(&s.workbook, &s.workbook.active().title);
    let status_bar = row()
        .key("calendar-status-bar")
        .w_full()
        .h(STATUS_BAR_H)
        .px(12.0)
        .items_center()
        .justify_between()
        .fill(c_chrome_bg())
        .border_sides([1.0, 0.0, 0.0, 0.0], c_border())
        .child(
            text(format!(
                "Calendar  ·  {}  ·  {} backlink(s)",
                cal.preview_text(),
                backlinks.len()
            ))
            .font(ui_style(11.0, 500.0, false, false))
            .color(c_chrome_text()),
        );

    pane.child(body).child(status_bar)
}

fn calendar_ribbon(s: &AppState) -> El {
    let month_title = s
        .workbook
        .active()
        .calendar
        .as_ref()
        .map(|c| format!("{} {}", CalendarDoc::month_name(c.month), c.year))
        .unwrap_or_default();

    row()
        .key("calendar-ribbon")
        .w_full()
        .h(CAL_RIBBON_H)
        .px(10.0)
        .py(4.0)
        .gap(8.0)
        .items_center()
        .fill(c_ribbon_bg())
        .border_sides([0.0, 0.0, 1.0, 0.0], c_border())
        .child(ribbon_group(
            "Month",
            row()
                .gap(6.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-cal-prev", &icons::UNDO, "Prev", false)
                        .on_press(|s: &mut AppState| s.calendar_shift_month(-1)),
                )
                .child(
                    text(month_title)
                        .font(ui_style(12.5, 700.0, false, false))
                        .color(c_text_primary()),
                )
                .child(
                    ribbon_large_btn("rb-cal-next", &icons::REDO, "Next", false)
                        .on_press(|s: &mut AppState| s.calendar_shift_month(1)),
                ),
        ))
        .child(ribbon_group(
            "Add Event",
            row()
                .gap(6.0)
                .items_center()
                .child(
                    row()
                        .w(180.0)
                        .h(30.0)
                        .px(9.0)
                        .items_center()
                        .radius(6.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_border())
                        .child(
                            text_input(&s.calendar_new_event, ui_style(12.0, 450.0, false, false))
                                .key("calendar-new-event-input")
                                .single_line()
                                .w_full()
                                .color(c_text_primary())
                                .placeholder("Event title…", c_text_muted())
                                .label("Event title")
                                .on_edit(|s: &mut AppState| &mut s.calendar_new_event)
                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.calendar_add_event()),
                        ),
                )
                .child(
                    row()
                        .w(78.0)
                        .h(30.0)
                        .px(8.0)
                        .items_center()
                        .radius(6.0)
                        .fill(c_canvas_bg())
                        .border(1.0, c_border())
                        .child(
                            text_input(&s.calendar_new_time, ui_style(12.0, 450.0, false, true))
                                .key("calendar-new-time-input")
                                .single_line()
                                .w_full()
                                .color(c_text_primary())
                                .placeholder("09:00", c_text_muted())
                                .label("Event time")
                                .on_edit(|s: &mut AppState| &mut s.calendar_new_time)
                                .on_submit(|s: &mut AppState, _tx: &mut rune::Tx| s.calendar_add_event()),
                        ),
                )
                .child(
                    ribbon_large_btn("rb-cal-add", &icons::COMPOSE, "Add", false)
                        .on_press(|s: &mut AppState| s.calendar_add_event()),
                ),
        ))
        .child(ribbon_group(
            "Export",
            row()
                .gap(4.0)
                .items_center()
                .child(
                    ribbon_large_btn("rb-cal-md", &icons::DOWNLOAD, "Export .md", false)
                        .on_press(|s: &mut AppState| s.calendar_export_md()),
                )
                .child(
                    ribbon_large_btn("rb-cal-pdf", &icons::PRINT, "Export PDF", false)
                        .on_press(|s: &mut AppState| s.export_active_pdf()),
                ),
        ))
}
