//! Calendar / Planner document model stored on `Sheet::calendar`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: u64,
    /// ISO date string `YYYY-MM-DD`.
    pub date: String,
    #[serde(default)]
    pub time: String,
    pub title: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CalendarDoc {
    pub year: i32,
    /// 1..=12
    pub month: u32,
    /// 1..=31
    pub selected_day: u32,
    #[serde(default)]
    pub events: Vec<CalendarEvent>,
    #[serde(default = "default_next_id")]
    pub next_id: u64,
}

fn default_next_id() -> u64 {
    1
}

impl Default for CalendarDoc {
    fn default() -> Self {
        Self::new()
    }
}

impl CalendarDoc {
    pub fn new() -> Self {
        Self {
            year: 2026,
            month: 12,
            selected_day: 28,
            events: vec![
                CalendarEvent {
                    id: 1,
                    date: "2026-12-28".into(),
                    time: "09:30".into(),
                    title: "Release planning".into(),
                    done: false,
                },
                CalendarEvent {
                    id: 2,
                    date: "2026-12-30".into(),
                    time: "14:00".into(),
                    title: "Year-end review".into(),
                    done: false,
                },
            ],
            next_id: 3,
        }
    }

    pub fn month_name(month: u32) -> &'static str {
        match month {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            12 => "December",
            _ => "Month",
        }
    }

    pub fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    pub fn days_in_month(year: i32, month: u32) -> u32 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => if Self::is_leap_year(year) { 29 } else { 28 },
            _ => 30,
        }
    }

    /// Weekday index for the 1st of `(year, month)` where `0 = Sunday .. 6 = Saturday` (Sakamoto).
    pub fn first_weekday(year: i32, month: u32) -> usize {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let mut y = year;
        let m = month.clamp(1, 12) as usize;
        if m < 3 {
            y -= 1;
        }
        ((y + y / 4 - y / 100 + y / 400 + T[m - 1] + 1).rem_euclid(7)) as usize
    }

    pub fn format_date(&self, day: u32) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, day)
    }

    pub fn selected_date(&self) -> String {
        self.format_date(self.selected_day.min(Self::days_in_month(self.year, self.month)).max(1))
    }

    pub fn shift_month(&mut self, delta: i32) {
        let total = self.year * 12 + (self.month as i32 - 1) + delta;
        self.year = total.div_euclid(12);
        self.month = (total.rem_euclid(12) + 1) as u32;
        self.selected_day = self.selected_day.min(Self::days_in_month(self.year, self.month)).max(1);
    }

    pub fn add_event(&mut self, title: impl Into<String>, time: impl Into<String>) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        let date = self.selected_date();
        self.events.push(CalendarEvent {
            id,
            date,
            time: time.into(),
            title: title.into(),
            done: false,
        });
        id
    }

    pub fn toggle_event(&mut self, id: u64) {
        if let Some(ev) = self.events.iter_mut().find(|e| e.id == id) {
            ev.done = !ev.done;
        }
    }

    pub fn delete_event(&mut self, id: u64) {
        self.events.retain(|e| e.id != id);
    }

    pub fn events_on(&self, day: u32) -> Vec<&CalendarEvent> {
        let target = self.format_date(day);
        self.events.iter().filter(|e| e.date == target).collect()
    }

    pub fn preview_text(&self) -> String {
        format!(
            "{} {} · {} events",
            Self::month_name(self.month),
            self.year,
            self.events.len()
        )
    }

    pub fn matches_search(&self, q: &str) -> bool {
        self.events
            .iter()
            .any(|e| e.title.to_lowercase().contains(q) || e.date.contains(q))
    }

    pub fn to_markdown(&self) -> String {
        let mut sorted = self.events.clone();
        sorted.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.time.cmp(&b.time)));
        let mut out = format!("## {} {}\n\n", Self::month_name(self.month), self.year);
        for ev in sorted {
            let mark = if ev.done { "x" } else { " " };
            let time = if ev.time.is_empty() {
                String::new()
            } else {
                format!("{} ", ev.time)
            };
            out.push_str(&format!("- [{mark}] **{}** {time}{}\n", ev.date, ev.title));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifts_months_and_manages_events() {
        let mut cal = CalendarDoc::new();
        cal.selected_day = 28;
        let id = cal.add_event("Ship v0.8", "10:00");
        assert!(cal.events_on(28).iter().any(|e| e.id == id));
        cal.toggle_event(id);
        assert!(cal.events.iter().find(|e| e.id == id).unwrap().done);
        cal.shift_month(1);
        assert_eq!((cal.year, cal.month), (2027, 1));
        assert_eq!(CalendarDoc::days_in_month(2024, 2), 29);
        assert_eq!(CalendarDoc::days_in_month(2026, 2), 28);
        cal.delete_event(id);
        assert!(cal.events.iter().all(|e| e.id != id));
    }
}
