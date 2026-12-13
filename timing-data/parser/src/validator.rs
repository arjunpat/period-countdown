//! Checks that a school's two files make sense together and builds [`SchoolData`].

use std::collections::HashMap;

use crate::{
    diagnostic::{Diagnostic, Span, SpanError},
    model::{
        CalendarDates, CalendarEntry, DEFAULT_NON_PERIODS, Date, Event, Preset, Repeat, SchoolData,
        Time,
    },
    parser::{CalendarItem, DateItem, Directive, DirectiveItem, RepeatItem, ScheduleItem},
    source::Source,
    tokenizer::{Token, TokenKind},
};

/// The directives of `school.txt`, sorted by kind.
struct SchoolFile {
    periods: Vec<Token>,
    non_periods: Option<Vec<Token>>,
    presets: Vec<ScheduleItem>,
}

/// The directives of `schedule.txt`, sorted by kind.
struct ScheduleFile {
    repeat: RepeatItem,
    calendar: Vec<CalendarItem>,
}

pub(crate) fn build(
    school_source: &Source,
    school_ast: Vec<Directive>,
    schedule_source: &Source,
    schedule_ast: Vec<Directive>,
) -> Result<SchoolData, Diagnostic> {
    let school = school_file(school_ast).map_err(|e| e.locate(school_source))?;
    check_school(&school).map_err(|e| e.locate(school_source))?;

    let schedule = schedule_file(schedule_ast).map_err(|e| e.locate(schedule_source))?;
    check_schedule(&schedule, &school.presets).map_err(|e| e.locate(schedule_source))?;

    Ok(to_model(school, schedule))
}

fn school_file(ast: Vec<Directive>) -> Result<SchoolFile, SpanError> {
    let mut periods = None;
    let mut non_periods = None;
    let mut presets = Vec::new();

    for Directive { asterisk, item } in ast {
        match item {
            DirectiveItem::Periods(names) => {
                if periods.replace(names).is_some() {
                    return Err(asterisk.error("found more than one periods directive"));
                }
            }
            DirectiveItem::NonPeriods(names) => {
                if non_periods.replace(names).is_some() {
                    return Err(asterisk.error("found more than one non-periods directive"));
                }
            }
            DirectiveItem::Schedule(preset) => {
                if presets
                    .iter()
                    .any(|p: &ScheduleItem| p.id.text() == preset.id.text())
                {
                    return Err(preset
                        .id
                        .error(format!(
                            "found more than one schedule `{}`",
                            preset.id.text()
                        ))
                        .hint("each schedule id must be unique"));
                }
                presets.push(preset);
            }
            DirectiveItem::Repeat(_) | DirectiveItem::Calendar(_) => {
                return Err(asterisk
                    .error("found invalid directive in school file")
                    .hint("expected periods, non-periods, or schedule"));
            }
        }
    }

    let Some(periods) = periods else {
        return Err(SpanError::new(
            Span::eof(),
            "found no periods directive in school file",
        ));
    };
    if presets.is_empty() {
        return Err(SpanError::new(
            Span::eof(),
            "found no schedules in school file",
        ));
    }

    Ok(SchoolFile {
        periods,
        non_periods,
        presets,
    })
}

fn schedule_file(ast: Vec<Directive>) -> Result<ScheduleFile, SpanError> {
    let mut repeat = None;
    let mut calendar = None;

    for Directive { asterisk, item } in ast {
        match item {
            DirectiveItem::Repeat(item) => {
                if repeat.replace(item).is_some() {
                    return Err(asterisk.error("found more than one repeat directive"));
                }
            }
            DirectiveItem::Calendar(items) => {
                if calendar.replace(items).is_some() {
                    return Err(asterisk.error("found more than one calendar directive"));
                }
            }
            DirectiveItem::Periods(_)
            | DirectiveItem::NonPeriods(_)
            | DirectiveItem::Schedule(_) => {
                return Err(asterisk
                    .error("found invalid directive in schedule file")
                    .hint("expected repeat or calendar"));
            }
        }
    }

    let Some(repeat) = repeat else {
        return Err(SpanError::new(
            Span::eof(),
            "found no repeat directive in schedule file",
        ));
    };

    Ok(ScheduleFile {
        repeat,
        calendar: calendar.unwrap_or_default(),
    })
}

/// Letters, digits, whitespace, and `: & /`.
fn is_valid_event_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c.is_whitespace() || ":&/".contains(c))
}

const EVENT_NAME_HINT: &str = "names may only contain letters, numbers, spaces, and any of : & /";

fn check_school(school: &SchoolFile) -> Result<(), SpanError> {
    for (index, period) in school.periods.iter().enumerate() {
        let name = period.text();
        if school.periods[..index].iter().any(|p| p.text() == name) {
            return Err(period
                .error(format!("found `{name}` more than once in periods"))
                .hint("each period is listed once"));
        }
        if DEFAULT_NON_PERIODS.contains(&name) {
            return Err(period
                .error(format!("found non-period `{name}` in periods"))
                .hint(format!(
                    "`{name}` is a non-period by default; choose a different name"
                )));
        }
        if !is_valid_event_name(name) {
            return Err(period
                .error(format!("invalid period name `{name}`"))
                .hint(EVENT_NAME_HINT));
        }
    }

    for non_period in school.non_periods.iter().flatten() {
        let name = non_period.text();
        if school.periods.iter().any(|p| p.text() == name) {
            return Err(non_period
                .error(format!("found `{name}` in non-periods"))
                .hint(format!("`{name}` cannot be both a period and a non-period")));
        }
        if DEFAULT_NON_PERIODS.contains(&name) {
            return Err(non_period
                .error(format!("found default non-period `{name}` in non-periods"))
                .hint(format!(
                    "`{name}` is a non-period by default, so remove it from here"
                )));
        }
        if !is_valid_event_name(name) {
            return Err(non_period
                .error(format!("invalid non-period name `{name}`"))
                .hint(EVENT_NAME_HINT));
        }
    }

    let event_names: Vec<&str> = school
        .periods
        .iter()
        .chain(school.non_periods.iter().flatten())
        .map(Token::text)
        .chain(DEFAULT_NON_PERIODS)
        .collect();

    for preset in &school.presets {
        let id = preset.id.text();
        let mut previous: Option<Time> = None;

        for event in &preset.events {
            let name = event.name.text();
            if !event_names.contains(&name) {
                return Err(event
                    .name
                    .error(format!("found unknown event `{name}` in schedule `{id}`"))
                    .hint(format!("events must be one of: {}", event_names.join(", "))));
            }

            let time = event.time.time();
            if previous.is_some_and(|previous| time <= previous) {
                return Err(event
                    .time
                    .error(format!("times in schedule `{id}` must increase"))
                    .hint("are you using 24-hour time?"));
            }
            previous = Some(time);
        }

        if let Some(last) = preset.events.last()
            && last.name.text() != "Free"
        {
            return Err(last
                .name
                .error(format!("last event in schedule `{id}` must be `Free`"))
                .hint("every schedule ends with `Free`, which marks the end of the day"));
        }
    }

    Ok(())
}

fn check_schedule(schedule: &ScheduleFile, presets: &[ScheduleItem]) -> Result<(), SpanError> {
    let preset_ids: Vec<&str> = presets.iter().map(|p| p.id.text()).collect();
    let find_preset = |token: &Token, place: &str| {
        presets
            .iter()
            .find(|preset| preset.id.text() == token.text())
            .ok_or_else(|| {
                token
                    .error(format!(
                        "found unknown schedule `{}` in {place}",
                        token.text()
                    ))
                    .hint(format!(
                        "schedules must be one of: {}",
                        preset_ids.join(", ")
                    ))
            })
    };

    let repeat = &schedule.repeat;
    if repeat.pattern.is_empty() {
        return Err(repeat
            .start
            .error("repeat pattern is empty")
            .hint("list one schedule id per line after the repeat directive, one for each day"));
    }
    let mut any_school_day = false;
    for id in &repeat.pattern {
        any_school_day |= !find_preset(id, "repeat")?.events.is_empty();
    }
    // The countdown searches back through the pattern for the last event; with
    // no events anywhere, it would search forever.
    if !any_school_day {
        return Err(repeat
            .start
            .error("every day in the repeat pattern has an empty schedule")
            .hint("at least one schedule in the pattern needs events"));
    }

    for item in &schedule.calendar {
        find_preset(&item.preset, "calendar")?;
        if let DateItem::Range(from, to) = &item.dates
            && to.date() <= from.date()
        {
            return Err(SpanError::new(
                Span::new(from.start, to.span().end),
                "date range must end after it starts",
            )
            .hint("for a single day, write just the date"));
        }
    }

    check_calendar_overrides(&schedule.calendar)
}

/// When calendar entries overlap, the later one wins on the shared days, so a
/// single day can be carved out of a longer break. An entry that loses every
/// one of its days has no effect, which is always a mistake.
fn check_calendar_overrides(calendar: &[CalendarItem]) -> Result<(), SpanError> {
    let days = |item: &CalendarItem| match &item.dates {
        DateItem::Single(date) => date.date().day_number()..=date.date().day_number(),
        DateItem::Range(from, to) => from.date().day_number()..=to.date().day_number(),
    };

    let mut owner = HashMap::new();
    for (index, item) in calendar.iter().enumerate() {
        for day in days(item) {
            owner.insert(day, index);
        }
    }

    for (index, item) in calendar.iter().enumerate() {
        if days(item).all(|day| owner[&day] != index) {
            let (first, last) = match &item.dates {
                DateItem::Single(date) => (date, date),
                DateItem::Range(from, to) => (from, to),
            };
            return Err(SpanError::new(
                Span::new(first.start, last.span().end),
                "calendar entry is completely overridden by later entries",
            )
            .hint("later entries take precedence on the same day; remove this one or move it after them"));
        }
    }
    Ok(())
}

fn to_model(school: SchoolFile, schedule: ScheduleFile) -> SchoolData {
    let names = |tokens: Vec<Token>| tokens.iter().map(|t| t.text().to_owned()).collect();

    SchoolData {
        periods: names(school.periods),
        non_periods: school.non_periods.map(names),
        presets: school
            .presets
            .into_iter()
            .map(|preset| Preset {
                id: preset.id.text().to_owned(),
                name: preset.name.text().to_owned(),
                events: preset
                    .events
                    .iter()
                    .map(|event| Event {
                        start: event.time.time(),
                        name: event.name.text().to_owned(),
                    })
                    .collect(),
            })
            .collect(),
        repeat: Repeat {
            start: schedule.repeat.start.date(),
            pattern: names(schedule.repeat.pattern),
        },
        calendar: schedule
            .calendar
            .into_iter()
            .map(|item| CalendarEntry {
                dates: match &item.dates {
                    DateItem::Single(date) => CalendarDates::Single(date.date()),
                    DateItem::Range(from, to) => CalendarDates::Range(from.date(), to.date()),
                },
                preset: item.preset.text().to_owned(),
                name: item.name.map(|name| name.text().to_owned()),
            })
            .collect(),
    }
}

/// Accessors for token values. The parser only builds each AST field from
/// tokens of the matching kind, so a mismatch is a bug in this crate.
impl Token {
    fn text(&self) -> &str {
        match &self.kind {
            TokenKind::Identifier(text) | TokenKind::PeriodName(text) | TokenKind::String(text) => {
                text
            }
            kind => panic!("expected a text token, found {kind:?}"),
        }
    }

    fn date(&self) -> Date {
        match self.kind {
            TokenKind::Date(date) => date,
            ref kind => panic!("expected a date token, found {kind:?}"),
        }
    }

    fn time(&self) -> Time {
        match self.kind {
            TokenKind::Time(time) => time,
            ref kind => panic!("expected a time token, found {kind:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Diagnostic, parse_school, source::Source};

    const SCHOOL: &str = "\
* periods
Period 1
Period 2

* non-periods
Tutorial

* schedule weekend \"Weekend\"

* schedule regular \"Regular Day\"
8:30 Period 1
9:20 Passing
9:25 Tutorial
10:00 Period 2
11:00 Free
";

    const SCHEDULE: &str = "\
* repeat 2024/8/4
weekend
regular
regular
regular
regular
regular
weekend

* calendar
2024/11/23-2024/12/1 weekend \"Thanksgiving Break\"
2024/12/2 regular
";

    fn parse(school: &str, schedule: &str) -> Result<crate::SchoolData, Diagnostic> {
        parse_school(
            &Source::new("school.txt", school),
            &Source::new("schedule.txt", schedule),
        )
    }

    /// Replaces the first occurrence of `from` in the school file and returns the error.
    fn school_error(from: &str, to: &str) -> Diagnostic {
        assert!(SCHOOL.contains(from), "{from:?} not in fixture");
        parse(&SCHOOL.replacen(from, to, 1), SCHEDULE).unwrap_err()
    }

    fn schedule_error(from: &str, to: &str) -> Diagnostic {
        assert!(SCHEDULE.contains(from), "{from:?} not in fixture");
        parse(SCHOOL, &SCHEDULE.replacen(from, to, 1)).unwrap_err()
    }

    #[test]
    fn builds_model() {
        let data = parse(SCHOOL, SCHEDULE).unwrap();
        assert_eq!(data.periods, ["Period 1", "Period 2"]);
        assert_eq!(
            data.non_periods.as_deref(),
            Some(&["Tutorial".to_owned()][..])
        );
        assert_eq!(data.presets.len(), 2);
        assert_eq!(data.presets[1].name, "Regular Day");
        assert_eq!(data.presets[1].events[0].start.to_string(), "8:30");
        assert_eq!(data.repeat.start.to_string(), "8/4/2024");
        assert_eq!(data.repeat.pattern.len(), 7);
        assert_eq!(data.calendar[0].name.as_deref(), Some("Thanksgiving Break"));
    }

    #[test]
    fn non_periods_and_calendar_are_optional() {
        let school = SCHOOL
            .replace("* non-periods\nTutorial\n", "")
            .replace("9:25 Tutorial\n", "");
        let schedule = &SCHEDULE[..SCHEDULE.find("* calendar").unwrap()];
        let data = parse(&school, schedule).unwrap();
        assert_eq!(data.non_periods, None);
        assert_eq!(data.calendar, []);

        let empty_section = parse(
            &SCHOOL
                .replace("Tutorial\n\n", "\n")
                .replace("9:25 Tutorial\n", ""),
            SCHEDULE,
        );
        assert_eq!(empty_section.unwrap().non_periods, Some(vec![]));
    }

    #[test]
    fn reports_school_errors_with_location() {
        let error = school_error("9:25 Tutorial", "9:25 Recess");
        assert_eq!(
            error.message,
            "found unknown event `Recess` in schedule `regular`"
        );
        assert_eq!(
            (error.file.as_str(), error.line, error.column),
            ("school.txt", 13, 6)
        );
        assert_eq!(error.width, 6);
    }

    #[test]
    fn school_errors() {
        let message = |from, to| school_error(from, to).message;
        assert_eq!(
            message("Period 2\n\n", "Lunch\n\n"),
            "found non-period `Lunch` in periods"
        );
        assert_eq!(
            message("Period 2\n\n", "Period 1\n\n"),
            "found `Period 1` more than once in periods"
        );
        assert_eq!(
            message("Tutorial\n", "Period 1\n"),
            "found `Period 1` in non-periods"
        );
        assert_eq!(
            message("Tutorial\n", "Free\n"),
            "found default non-period `Free` in non-periods"
        );
        assert_eq!(
            message("Period 2\n\n", "Period 2!\n\n"),
            "invalid period name `Period 2!`"
        );
        assert_eq!(
            message("10:00", "9:20"),
            "times in schedule `regular` must increase"
        );
        assert_eq!(
            message("11:00 Free", "11:00 Period 1"),
            "last event in schedule `regular` must be `Free`"
        );
        assert_eq!(
            message("regular \"Regular Day\"", "weekend \"Again\""),
            "found more than one schedule `weekend`"
        );
        assert_eq!(
            message("* periods\nPeriod 1\nPeriod 2\n", ""),
            "found no periods directive in school file"
        );
        assert_eq!(
            message("* schedule weekend \"Weekend\"", "* repeat 2024/1/1"),
            "found invalid directive in school file"
        );
    }

    #[test]
    fn schedule_errors() {
        let message = |from, to| schedule_error(from, to).message;
        assert_eq!(
            message("regular\nweekend\n\n", "regular\nholiday\n\n"),
            "found unknown schedule `holiday` in repeat"
        );
        assert_eq!(
            message("2024/12/2 regular", "2024/12/2 finals"),
            "found unknown schedule `finals` in calendar"
        );
        assert_eq!(
            message("2024/11/23-2024/12/1", "2024/12/1-2024/11/23"),
            "date range must end after it starts"
        );
        assert_eq!(
            message("2024/11/23-2024/12/1", "2024/12/1-2024/12/1"),
            "date range must end after it starts"
        );
        assert_eq!(
            message("* calendar", "* calendar\n\n* calendar"),
            "found more than one calendar directive"
        );
        assert_eq!(
            message(
                "weekend\nregular\nregular\nregular\nregular\nregular\nweekend\n",
                "weekend\n"
            ),
            "every day in the repeat pattern has an empty schedule"
        );
        assert!(
            schedule_error(
                "weekend\nregular\nregular\nregular\nregular\nregular\nweekend\n",
                ""
            )
            .message
            .starts_with("repeat pattern is empty")
        );
    }

    #[test]
    fn calendar_overrides() {
        // A school day inside a break is fine: the later entry wins that day.
        let carve_out = SCHEDULE.replace(
            "2024/12/2 regular",
            "2024/12/2 regular\n2024/12/16-2025/1/5 weekend \"Winter Break\"\n2025/1/2 regular",
        );
        assert!(parse(SCHOOL, &carve_out).is_ok());

        // An entry whose every day is replaced later does nothing.
        let shadowed = SCHEDULE.replace(
            "2024/11/23-2024/12/1",
            "2024/11/25 regular\n2024/11/23-2024/12/1",
        );
        let error = parse(SCHOOL, &shadowed).unwrap_err();
        assert_eq!(
            error.message,
            "calendar entry is completely overridden by later entries"
        );
        assert_eq!((error.line, error.column, error.width), (11, 1, 10));
    }

    #[test]
    fn missing_repeat_points_at_end_of_file() {
        let error = parse(SCHOOL, "* calendar\n2024/12/2 regular\n").unwrap_err();
        assert_eq!(error.message, "found no repeat directive in schedule file");
        assert_eq!((error.file.as_str(), error.line), ("schedule.txt", 2));
    }
}
