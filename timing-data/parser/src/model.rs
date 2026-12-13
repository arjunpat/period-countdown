//! The validated contents of a school's data files.

use std::fmt;

/// A calendar date. Construct with [`Date::new`], which rejects impossible dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    // Field order matters: the derived ordering compares year, then month, then day.
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    /// Returns `None` unless the date exists, for years 2000 and later.
    ///
    /// The lower bound catches two-digit years such as `24/1/2`.
    pub fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let days_in_month = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };
        (year >= 2000 && (1..=days_in_month).contains(&day)).then_some(Self { year, month, day })
    }

    pub fn year(self) -> u16 {
        self.year
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    /// Days since 1970-01-01, for counting and comparing days.
    pub fn day_number(self) -> i64 {
        // Howard Hinnant's days_from_civil, with years starting in March so
        // the leap day falls at the end.
        let (month, day) = (i64::from(self.month), i64::from(self.day));
        let year = i64::from(self.year) - i64::from(month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }
}

/// Formats as `M/D/YYYY`, the format the API has always served.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}/{}", self.month, self.day, self.year)
    }
}

/// A time of day in 24-hour time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time {
    hour: u8,
    minute: u8,
}

impl Time {
    pub fn new(hour: u8, minute: u8) -> Option<Self> {
        (hour < 24 && minute < 60).then_some(Self { hour, minute })
    }

    pub fn hour(self) -> u8 {
        self.hour
    }

    pub fn minute(self) -> u8 {
        self.minute
    }
}

/// Formats as `H:MM`, for example `8:05` or `13:30`.
impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{:02}", self.hour, self.minute)
    }
}

/// Everything known about one school's schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchoolData {
    /// Periods users may rename or attach a meeting link to.
    pub periods: Vec<String>,
    /// Extra event names users may not customize, beyond the defaults in
    /// [`DEFAULT_NON_PERIODS`]. `None` when the school file has no
    /// `* non-periods` section; the API omits the field in that case.
    pub non_periods: Option<Vec<String>>,
    /// Every schedule defined in the school file, in file order.
    pub presets: Vec<Preset>,
    pub repeat: Repeat,
    pub calendar: Vec<CalendarEntry>,
}

impl SchoolData {
    /// Presets used by the repeat pattern or the calendar, in file order.
    pub fn used_presets(&self) -> impl Iterator<Item = &Preset> {
        self.presets.iter().filter(|preset| {
            self.repeat.pattern.contains(&preset.id)
                || self.calendar.iter().any(|entry| entry.preset == preset.id)
        })
    }
}

/// Event names that are never periods, at every school.
pub const DEFAULT_NON_PERIODS: [&str; 5] = ["Free", "Brunch", "Break", "Lunch", "Passing"];

/// A named day schedule, such as "Schedule A" or "Weekend".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset {
    /// The identifier used by the repeat pattern and calendar, such as `schedule-a`.
    pub id: String,
    /// The name shown to users, such as `Schedule A`.
    pub name: String,
    /// Events in increasing time order. Empty for days without school.
    pub events: Vec<Event>,
}

/// One entry in a day schedule: an event that starts at `start` and lasts
/// until the next event starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub start: Time,
    pub name: String,
}

/// The weekly (or longer) pattern of presets that applies when the calendar
/// doesn't say otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repeat {
    /// The date on which the first preset in `pattern` applies.
    pub start: Date,
    /// Preset ids, one per day, repeating from `start`.
    pub pattern: Vec<String>,
}

/// A calendar override: a preset for a specific day or range of days.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarEntry {
    pub dates: CalendarDates,
    /// The preset id that applies on these dates.
    pub preset: String,
    /// A name to show instead of the preset's, such as "Winter Break".
    pub name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarDates {
    Single(Date),
    /// An inclusive range; the end is always after the start.
    Range(Date, Date),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_rejects_impossible_dates() {
        assert!(Date::new(2024, 2, 29).is_some());
        assert!(Date::new(2025, 2, 29).is_none());
        assert!(Date::new(2100, 2, 29).is_none());
        assert!(Date::new(2000, 2, 29).is_some());
        assert!(Date::new(2024, 4, 31).is_none());
        assert!(Date::new(2024, 13, 1).is_none());
        assert!(Date::new(2024, 1, 0).is_none());
        assert!(Date::new(24, 1, 1).is_none());
    }

    #[test]
    fn dates_order_chronologically() {
        assert!(Date::new(2024, 12, 31) < Date::new(2025, 1, 1));
        assert!(Date::new(2025, 1, 31) < Date::new(2025, 2, 1));
    }

    #[test]
    fn day_numbers() {
        let day = |y, m, d| Date::new(y, m, d).unwrap().day_number();
        assert_eq!(day(2000, 1, 1), 10_957);
        assert_eq!(day(2024, 3, 1) - day(2024, 2, 28), 2);
        assert_eq!(day(2025, 3, 1) - day(2025, 2, 28), 1);
        assert_eq!(day(2026, 1, 1) - day(2025, 12, 31), 1);
    }

    #[test]
    fn formats_dates_and_times_for_the_api() {
        assert_eq!(Date::new(2024, 8, 5).unwrap().to_string(), "8/5/2024");
        assert_eq!(Time::new(8, 5).unwrap().to_string(), "8:05");
        assert_eq!(Time::new(13, 30).unwrap().to_string(), "13:30");
    }
}
