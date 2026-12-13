//! The JSON documents the API serves for each school.
//!
//! These shapes, key order included, are a public contract: the frontends
//! and browsers' caches rely on them, so they must not change.

use serde::{Serialize, Serializer, ser::SerializeMap};

use crate::{
    dataset::School,
    model::{CalendarDates, Preset, SchoolData},
};

/// `GET /school/:id`: periods, the presets in use, and non-periods if any.
pub fn school_json(school: &SchoolData) -> String {
    #[derive(Serialize)]
    struct SchoolJson<'a> {
        periods: &'a [String],
        presets: Presets<'a>,
        #[serde(rename = "nonPeriods", skip_serializing_if = "Option::is_none")]
        non_periods: Option<&'a [String]>,
    }

    to_string(&SchoolJson {
        periods: &school.periods,
        presets: Presets(school.used_presets().collect()),
        non_periods: school.non_periods.as_deref(),
    })
}

/// `GET /schedule/:id`: the repeat pattern and the calendar.
pub fn schedule_json(school: &SchoolData) -> String {
    #[derive(Serialize)]
    struct ScheduleJson<'a> {
        defaults: Defaults<'a>,
        calendar: Vec<CalendarItem<'a>>,
    }

    #[derive(Serialize)]
    struct Defaults<'a> {
        start: String,
        pattern: &'a [String],
    }

    #[derive(Serialize)]
    struct CalendarItem<'a> {
        #[serde(skip_serializing_if = "Option::is_none")]
        date: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        from: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        to: Option<String>,
        content: Content<'a>,
    }

    #[derive(Serialize)]
    struct Content<'a> {
        #[serde(skip_serializing_if = "Option::is_none")]
        n: Option<&'a str>,
        t: &'a str,
    }

    to_string(&ScheduleJson {
        defaults: Defaults {
            start: school.repeat.start.to_string(),
            pattern: &school.repeat.pattern,
        },
        calendar: school
            .calendar
            .iter()
            .map(|entry| {
                let (date, from, to) = match entry.dates {
                    CalendarDates::Single(date) => (Some(date.to_string()), None, None),
                    CalendarDates::Range(from, to) => {
                        (None, Some(from.to_string()), Some(to.to_string()))
                    }
                };
                CalendarItem {
                    date,
                    from,
                    to,
                    content: Content {
                        n: entry.name.as_deref(),
                        t: &entry.preset,
                    },
                }
            })
            .collect(),
    })
}

/// `GET /periods/:id`: just the period names.
pub fn periods_json(school: &SchoolData) -> String {
    to_string(&school.periods)
}

/// `GET /schools`: every live school's name and id, in directory order.
pub fn schools_json(schools: &[School]) -> String {
    #[derive(Serialize)]
    struct Entry<'a> {
        n: &'a str,
        id: &'a str,
    }

    to_string(
        &schools
            .iter()
            .map(|school| Entry {
                n: &school.name,
                id: &school.id,
            })
            .collect::<Vec<_>>(),
    )
}

/// Presets as a JSON object keyed by id, keeping file order.
struct Presets<'a>(Vec<&'a Preset>);

impl Serialize for Presets<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct PresetJson<'a> {
            n: &'a str,
            s: Vec<EventJson<'a>>,
        }

        #[derive(Serialize)]
        struct EventJson<'a> {
            f: String,
            n: &'a str,
        }

        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for preset in &self.0 {
            let events = preset
                .events
                .iter()
                .map(|event| EventJson {
                    f: event.start.to_string(),
                    n: &event.name,
                })
                .collect();
            map.serialize_entry(
                &preset.id,
                &PresetJson {
                    n: &preset.name,
                    s: events,
                },
            )?;
        }
        map.end()
    }
}

fn to_string(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("these types always serialize to JSON")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_school, source::Source};

    fn data(school: &str, schedule: &str) -> SchoolData {
        parse_school(
            &Source::new("school.txt", school),
            &Source::new("schedule.txt", schedule),
        )
        .unwrap()
    }

    const SCHOOL: &str = "* periods\nPeriod 1\n\n* schedule weekend \"Weekend\"\n\n\
        * schedule unused \"Unused\"\n\n* schedule a \"A Day\"\n8:05 Period 1\n13:00 Free\n";
    const SCHEDULE: &str = "* repeat 2021/8/8\nweekend\na\n\n* calendar\n2024/6/7-2024/8/12 weekend \"Summer\"\n2024/8/19 a\n";

    #[test]
    fn school_shape_drops_unused_presets() {
        assert_eq!(
            school_json(&data(SCHOOL, SCHEDULE)),
            r#"{"periods":["Period 1"],"presets":{"weekend":{"n":"Weekend","s":[]},"a":{"n":"A Day","s":[{"f":"8:05","n":"Period 1"},{"f":"13:00","n":"Free"}]}}}"#
        );
    }

    #[test]
    fn school_includes_non_periods_only_when_declared() {
        let with_section =
            SCHOOL.replace("* schedule weekend", "* non-periods\n\n* schedule weekend");
        assert!(school_json(&data(&with_section, SCHEDULE)).ends_with(r#","nonPeriods":[]}"#));
    }

    #[test]
    fn schedule_shape() {
        assert_eq!(
            schedule_json(&data(SCHOOL, SCHEDULE)),
            r#"{"defaults":{"start":"8/8/2021","pattern":["weekend","a"]},"calendar":[{"from":"6/7/2024","to":"8/12/2024","content":{"n":"Summer","t":"weekend"}},{"date":"8/19/2024","content":{"t":"a"}}]}"#
        );
    }

    #[test]
    fn periods() {
        assert_eq!(periods_json(&data(SCHOOL, SCHEDULE)), r#"["Period 1"]"#);
    }
}
