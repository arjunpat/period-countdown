//! Splits a data file into tokens.
//!
//! The format is line-oriented. Directives start with `*`, `#` starts a
//! comment, and two constructs read free text to the end of the line: the
//! name after a time (`8:30 Period 1`), and each line of a `* periods` or
//! `* non-periods` section.

use crate::{
    diagnostic::{Span, SpanError},
    model::{Date, Time},
    source::Source,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub kind: TokenKind,
    /// The text of the token as written.
    pub lexeme: String,
    /// Offset of the token's first character.
    pub start: usize,
}

impl Token {
    pub fn span(&self) -> Span {
        let len = self.lexeme.chars().count().max(1);
        Span::new(self.start, self.start + len - 1)
    }

    pub fn error(&self, message: impl Into<String>) -> SpanError {
        SpanError::new(self.span(), message)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TokenKind {
    Asterisk,
    NewLine,
    Hyphen,

    Identifier(String),
    /// Free text naming an event, read to the end of the line.
    PeriodName(String),
    /// A double-quoted string, without its quotes.
    String(String),
    Date(Date),
    Time(Time),

    // Directive keywords.
    Repeat,
    Calendar,
    Periods,
    NonPeriods,
    Schedule,
}

pub(crate) fn tokenize(source: &Source) -> Result<Vec<Token>, SpanError> {
    Tokenizer {
        chars: source.chars(),
        pos: 0,
        tokens: Vec::new(),
    }
    .run()
}

struct Tokenizer<'a> {
    chars: &'a [char],
    pos: usize,
    tokens: Vec<Token>,
}

impl Tokenizer<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    /// Consumes characters while `pred` holds and returns them.
    fn eat_while(&mut self, pred: impl Fn(char) -> bool) -> String {
        let mut text = String::new();
        while let Some(c) = self.peek().filter(|&c| pred(c)) {
            text.push(c);
            self.pos += 1;
        }
        text
    }

    fn skip_comment(&mut self) {
        self.eat_while(|c| c != '\n');
    }

    fn push(&mut self, kind: TokenKind, lexeme: impl Into<String>, start: usize) {
        self.tokens.push(Token {
            kind,
            lexeme: lexeme.into(),
            start,
        });
    }

    fn run(mut self) -> Result<Vec<Token>, SpanError> {
        while let Some(c) = self.peek() {
            let start = self.pos;
            match c {
                ' ' => self.pos += 1,
                '#' => self.skip_comment(),
                '\n' => {
                    self.pos += 1;
                    self.push(TokenKind::NewLine, "\n", start);
                }
                '*' => {
                    self.pos += 1;
                    self.push(TokenKind::Asterisk, "*", start);
                }
                '-' => {
                    self.pos += 1;
                    self.push(TokenKind::Hyphen, "-", start);
                }
                '"' => self.string()?,
                '0'..='9' => self.date_or_time()?,
                'a'..='z' => self.word()?,
                _ => {
                    return Err(SpanError::new(
                        Span::new(start, start),
                        format!("unexpected character: {c:?} (unicode: {})", u32::from(c)),
                    )
                    .hint("expected a-z, A-Z, 0-9, *, #, \", -, :, /, a newline, or a space"));
                }
            }
        }
        Ok(self.tokens)
    }

    fn string(&mut self) -> Result<(), SpanError> {
        let start = self.pos;
        self.pos += 1; // opening quote
        let text = self.eat_while(|c| c != '"' && c != '\n');
        if self.bump() != Some('"') {
            return Err(
                SpanError::new(Span::new(start, self.pos - 1), "unterminated string")
                    .hint("strings must be enclosed in double quotes on a single line"),
            );
        }

        let lexeme = format!("\"{text}\"");
        let allowed = |c: char| c.is_ascii_alphanumeric() || " -'()./".contains(c);
        if text.is_empty() || !text.chars().all(allowed) {
            return Err(SpanError::new(
                Span::new(start, self.pos - 1),
                "string contains invalid characters",
            )
            .hint("expected a-z, A-Z, 0-9, space, and any of - ' ( ) . /"));
        }

        self.push(TokenKind::String(text), lexeme, start);
        Ok(())
    }

    fn date_or_time(&mut self) -> Result<(), SpanError> {
        let start = self.pos;
        let lexeme = self.eat_while(|c| c.is_ascii_digit() || c == ':' || c == '/');
        let span = Span::new(start, self.pos - 1);

        if !lexeme.contains(':') {
            let date = parse_date(&lexeme).ok_or_else(|| {
                SpanError::new(span, "invalid date").hint("expected a real date as YYYY/MM/DD")
            })?;
            self.push(TokenKind::Date(date), lexeme, start);
            return Ok(());
        }

        let time = parse_time(&lexeme).ok_or_else(|| {
            SpanError::new(span, "invalid time").hint("expected 24-hour time as HH:MM")
        })?;
        self.push(TokenKind::Time(time), lexeme, start);

        // A time is always followed by a space and the name of the event.
        if self.bump() != Some(' ') {
            return Err(SpanError::new(
                Span::new(self.pos - 1, self.pos - 1),
                "expected space after time",
            )
            .hint("schedule items look like `{time} {event name}`"));
        }
        self.free_text_name(start)
    }

    /// Reads an event name to the end of the line (or a comment).
    fn free_text_name(&mut self, time_start: usize) -> Result<(), SpanError> {
        self.eat_while(|c| c == ' ');
        let start = self.pos;
        let raw = self.eat_while(|c| c != '\n' && c != '#');
        let name = raw.trim_end();
        if name.is_empty() {
            return Err(SpanError::new(
                Span::new(time_start, start - 1),
                "expected event name after time",
            )
            .hint("schedule items look like `{time} {event name}`"));
        }
        self.push(TokenKind::PeriodName(name.to_owned()), name, start);
        Ok(())
    }

    fn word(&mut self) -> Result<(), SpanError> {
        let start = self.pos;
        let lexeme = self.eat_while(|c| c != ' ' && c != '\n' && c != '#');
        let span = Span::new(start, self.pos - 1);
        let after_asterisk = matches!(
            self.tokens.last(),
            Some(Token {
                kind: TokenKind::Asterisk,
                ..
            })
        );

        let kind = match lexeme.as_str() {
            "repeat" => TokenKind::Repeat,
            "calendar" => TokenKind::Calendar,
            "schedule" | "periods" | "non-periods" if !after_asterisk => {
                return Err(SpanError::new(
                    span,
                    format!("{lexeme} must be preceded by an asterisk"),
                )
                .hint("directives look like `* {directive}`"));
            }
            "schedule" => TokenKind::Schedule,
            "periods" | "non-periods" => {
                let kind = if lexeme == "periods" {
                    TokenKind::Periods
                } else {
                    TokenKind::NonPeriods
                };
                self.push(kind, lexeme, start);
                self.name_list();
                return Ok(());
            }
            _ if is_identifier(&lexeme) => TokenKind::Identifier(lexeme.clone()),
            _ => {
                return Err(SpanError::new(span, "invalid identifier").hint(
                    "identifiers use a-z, 0-9, and single hyphens, start with a letter, \
                     and don't end with a hyphen",
                ));
            }
        };
        self.push(kind, lexeme, start);
        Ok(())
    }

    /// Reads the lines of a `* periods` or `* non-periods` section, one name
    /// per line, up to the next directive.
    fn name_list(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                '*' => break,
                '\n' => {
                    self.push(TokenKind::NewLine, "\n", self.pos);
                    self.pos += 1;
                }
                '#' => self.skip_comment(),
                _ => {
                    self.eat_while(|c| c == ' ');
                    let start = self.pos;
                    let raw = self.eat_while(|c| c != '\n' && c != '#' && c != '*');
                    let name = raw.trim_end();
                    if !name.is_empty() {
                        self.push(TokenKind::PeriodName(name.to_owned()), name, start);
                    }
                }
            }
        }
    }
}

/// Identifiers name presets: lowercase letters, digits, and single hyphens,
/// starting with a letter and not ending with a hyphen. For example `schedule-a`.
fn is_identifier(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && !text.ends_with('-')
        && !text.contains("--")
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Parses `YYYY/M/D`.
fn parse_date(text: &str) -> Option<Date> {
    let mut parts = text.split('/');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    Date::new(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?)
}

/// Parses `H:MM` in 24-hour time.
fn parse_time(text: &str) -> Option<Time> {
    let (hour, minute) = text.split_once(':')?;
    if minute.len() != 2 {
        return None;
    }
    Time::new(hour.parse().ok()?, minute.parse().ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<TokenKind> {
        tokenize(&Source::new("t", text))
            .unwrap()
            .into_iter()
            .map(|t| t.kind)
            .filter(|k| *k != TokenKind::NewLine)
            .collect()
    }

    fn error(text: &str) -> SpanError {
        tokenize(&Source::new("t", text)).unwrap_err()
    }

    #[test]
    fn schedule_lines() {
        assert_eq!(
            kinds("* schedule schedule-a \"Schedule A\"\n8:30 Period 1  # first\n"),
            [
                TokenKind::Asterisk,
                TokenKind::Schedule,
                TokenKind::Identifier("schedule-a".into()),
                TokenKind::String("Schedule A".into()),
                TokenKind::Time(Time::new(8, 30).unwrap()),
                TokenKind::PeriodName("Period 1".into()),
            ]
        );
    }

    #[test]
    fn calendar_range_with_name() {
        assert_eq!(
            kinds("2024/6/7-2024/8/12 weekend \"Summer Vacation\""),
            [
                TokenKind::Date(Date::new(2024, 6, 7).unwrap()),
                TokenKind::Hyphen,
                TokenKind::Date(Date::new(2024, 8, 12).unwrap()),
                TokenKind::Identifier("weekend".into()),
                TokenKind::String("Summer Vacation".into()),
            ]
        );
    }

    #[test]
    fn name_list_trims_and_skips_comments_and_blank_lines() {
        let tokens = tokenize(&Source::new(
            "t",
            "* periods\n  Period 1  \n\n   \n# note\nPeriod 2 # x\n",
        ))
        .unwrap();
        let names: Vec<_> = tokens
            .iter()
            .filter_map(|t| match &t.kind {
                TokenKind::PeriodName(n) => Some((n.as_str(), t.start)),
                _ => None,
            })
            .collect();
        assert_eq!(names, [("Period 1", 12), ("Period 2", 35)]);
    }

    #[test]
    fn rejects_two_digit_years_and_impossible_dates() {
        assert_eq!(error("23/11/22 weekend").message, "invalid date");
        assert_eq!(error("2025/2/29 weekend").message, "invalid date");
        assert_eq!(error("2025/2 weekend").message, "invalid date");
    }

    #[test]
    fn rejects_bad_times() {
        assert_eq!(error("24:00 Free").message, "invalid time");
        assert_eq!(error("8:5 Free").message, "invalid time");
        assert_eq!(error("8:30Free").message, "expected space after time");
        assert_eq!(error("8:30 \n").message, "expected event name after time");
    }

    #[test]
    fn rejects_bad_strings() {
        assert_eq!(error("x \"open\n").message, "unterminated string");
        assert_eq!(
            error("x \"a;b\"").message,
            "string contains invalid characters"
        );
        assert_eq!(
            error("x \"\"").message,
            "string contains invalid characters"
        );
    }

    #[test]
    fn directives_need_an_asterisk() {
        let err = error("schedule a \"A\"");
        assert_eq!(err.message, "schedule must be preceded by an asterisk");
        assert_eq!(err.span, Span::new(0, 7));
    }

    #[test]
    fn identifiers() {
        for ok in ["a", "a-b", "schedule-a", "finals-day-1", "sat-oct-2024"] {
            assert!(is_identifier(ok), "{ok}");
        }
        for bad in ["-a", "a-", "a--b", "1a", "A", "a_b"] {
            assert!(!is_identifier(bad), "{bad}");
        }
        assert_eq!(
            error("Schedule").message,
            "unexpected character: 'S' (unicode: 83)"
        );
        assert_eq!(error("bad_name").message, "invalid identifier");
    }
}
