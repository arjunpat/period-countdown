//! Parser and validator for periods.io school schedule data.
//!
//! Each school has two files:
//!
//! - `school.txt` lists the school's periods and defines its day schedules:
//!
//!   ```text
//!   * periods
//!   Period 1
//!
//!   * schedule schedule-a "Schedule A"
//!   8:30 Period 1
//!   9:20 Free
//!   ```
//!
//! - `schedule.txt` says which schedule applies on each day: a repeating
//!   pattern, plus calendar overrides:
//!
//!   ```text
//!   * repeat 2021/8/8
//!   weekend
//!   schedule-a
//!
//!   * calendar
//!   2024/11/23-2024/12/1 weekend "Thanksgiving Break"
//!   ```
//!
//! [`Dataset::load`] reads every school listed in a directory, and the
//! functions in [`json`] produce the documents the API serves.

mod dataset;
mod diagnostic;
pub mod json;
mod model;
mod parser;
mod source;
mod tokenizer;
mod validator;

pub use dataset::{Dataset, LoadError, School};
pub use diagnostic::Diagnostic;
pub use model::{
    CalendarDates, CalendarEntry, DEFAULT_NON_PERIODS, Date, Event, Preset, Repeat, SchoolData,
    Time,
};
pub use source::Source;

/// Parses and validates one school from its two files.
pub fn parse_school(school: &Source, schedule: &Source) -> Result<SchoolData, Diagnostic> {
    let parse = |source: &Source| {
        tokenizer::tokenize(source)
            .and_then(parser::parse)
            .map_err(|error| error.locate(source))
    };

    validator::build(school, parse(school)?, schedule, parse(schedule)?)
}
