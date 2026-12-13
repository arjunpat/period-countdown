//! Groups tokens into directives (`* periods`, `* schedule ...`, and so on).
//!
//! This stage checks only the shape of each directive. Whether the directives
//! make sense together is checked in [`crate::validator`].

use std::collections::VecDeque;

use crate::{
    diagnostic::{Span, SpanError},
    tokenizer::{Token, TokenKind},
};

#[derive(Debug)]
pub(crate) struct Directive {
    /// The `*` that starts the directive, for errors about the whole directive.
    pub asterisk: Token,
    pub item: DirectiveItem,
}

#[derive(Debug)]
pub(crate) enum DirectiveItem {
    Periods(Vec<Token>),
    NonPeriods(Vec<Token>),
    Schedule(ScheduleItem),
    Calendar(Vec<CalendarItem>),
    Repeat(RepeatItem),
}

#[derive(Debug)]
pub(crate) struct ScheduleItem {
    pub id: Token,
    pub name: Token,
    pub events: Vec<EventItem>,
}

#[derive(Debug)]
pub(crate) struct EventItem {
    pub time: Token,
    pub name: Token,
}

#[derive(Debug)]
pub(crate) struct RepeatItem {
    pub start: Token,
    pub pattern: Vec<Token>,
}

#[derive(Debug)]
pub(crate) struct CalendarItem {
    pub dates: DateItem,
    pub preset: Token,
    pub name: Option<Token>,
}

#[derive(Debug)]
pub(crate) enum DateItem {
    Single(Token),
    Range(Token, Token),
}

pub(crate) fn parse(tokens: Vec<Token>) -> Result<Vec<Directive>, SpanError> {
    Parser {
        tokens: tokens.into(),
    }
    .directives()
}

struct Parser {
    tokens: VecDeque<Token>,
}

impl Parser {
    fn peek_kind(&self) -> Option<&TokenKind> {
        self.tokens.front().map(|t| &t.kind)
    }

    fn next(&mut self) -> Result<Token, SpanError> {
        self.tokens
            .pop_front()
            .ok_or_else(|| SpanError::new(Span::eof(), "unexpected end of file"))
    }

    /// Takes the next token if `pred` accepts its kind.
    fn next_if(&mut self, pred: impl Fn(&TokenKind) -> bool) -> Option<Token> {
        if self.peek_kind().is_some_and(pred) {
            self.tokens.pop_front()
        } else {
            None
        }
    }

    /// Takes the next token, which must match `pred`, or fails with `message`.
    fn expect(
        &mut self,
        pred: impl Fn(&TokenKind) -> bool,
        message: &str,
        hint: Option<&str>,
    ) -> Result<Token, SpanError> {
        let token = self.next()?;
        if pred(&token.kind) {
            return Ok(token);
        }
        let error = token.error(message);
        Err(match hint {
            Some(hint) => error.hint(hint),
            None => error,
        })
    }

    fn skip_newlines(&mut self) {
        while self.next_if(|k| *k == TokenKind::NewLine).is_some() {}
    }

    fn end_of_header(&mut self) -> Result<(), SpanError> {
        self.expect(
            |k| *k == TokenKind::NewLine,
            "expected newline after directive header",
            None,
        )
        .map(drop)
    }

    fn directives(mut self) -> Result<Vec<Directive>, SpanError> {
        let mut directives = Vec::new();
        self.skip_newlines();

        while !self.tokens.is_empty() {
            let asterisk = self.expect(
                |k| *k == TokenKind::Asterisk,
                "unexpected token",
                Some("everything must be part of a directive, which starts with `*`"),
            )?;
            let keyword = self.next()?;
            let item = match keyword.kind {
                TokenKind::Repeat => self.repeat()?,
                TokenKind::Calendar => self.calendar()?,
                TokenKind::Periods => DirectiveItem::Periods(self.name_list()?),
                TokenKind::NonPeriods => DirectiveItem::NonPeriods(self.name_list()?),
                TokenKind::Schedule => self.schedule()?,
                _ => {
                    return Err(keyword.error("invalid directive name").hint(
                        "directives are an asterisk followed by periods, non-periods, \
                         schedule, repeat, or calendar",
                    ));
                }
            };
            directives.push(Directive { asterisk, item });
            self.skip_newlines();
        }

        Ok(directives)
    }

    fn repeat(&mut self) -> Result<DirectiveItem, SpanError> {
        let start = self.expect(
            |k| matches!(k, TokenKind::Date(_)),
            "expected date after repeat directive",
            Some("this is the date the repeat pattern starts on"),
        )?;
        self.end_of_header()?;

        let mut pattern = Vec::new();
        loop {
            self.skip_newlines();
            match self.next_if(|k| matches!(k, TokenKind::Identifier(_))) {
                Some(id) => pattern.push(id),
                None => break,
            }
        }

        Ok(DirectiveItem::Repeat(RepeatItem { start, pattern }))
    }

    fn name_list(&mut self) -> Result<Vec<Token>, SpanError> {
        self.end_of_header()?;

        let mut names = Vec::new();
        loop {
            self.skip_newlines();
            match self.next_if(|k| matches!(k, TokenKind::PeriodName(_))) {
                Some(name) => names.push(name),
                None => break,
            }
        }
        Ok(names)
    }

    fn schedule(&mut self) -> Result<DirectiveItem, SpanError> {
        let id = self.expect(
            |k| matches!(k, TokenKind::Identifier(_)),
            "expected schedule id after schedule directive",
            Some("a schedule id uses a-z, 0-9, and hyphens, such as schedule-a"),
        )?;
        let name = self.expect(
            |k| matches!(k, TokenKind::String(_)),
            "expected human-readable name after schedule id",
            Some("enclose the name in double quotes, such as \"Schedule A\""),
        )?;
        self.end_of_header()?;

        let mut events = Vec::new();
        loop {
            self.skip_newlines();
            let Some(time) = self.next_if(|k| matches!(k, TokenKind::Time(_))) else {
                break;
            };
            // The tokenizer always follows a time with the event name.
            let name = self.expect(
                |k| matches!(k, TokenKind::PeriodName(_)),
                "expected event name after time",
                None,
            )?;
            events.push(EventItem { time, name });
        }

        Ok(DirectiveItem::Schedule(ScheduleItem { id, name, events }))
    }

    fn calendar(&mut self) -> Result<DirectiveItem, SpanError> {
        self.end_of_header()?;

        let mut items = Vec::new();
        loop {
            self.skip_newlines();
            let Some(from) = self.next_if(|k| matches!(k, TokenKind::Date(_))) else {
                break;
            };

            let dates = if self.next_if(|k| *k == TokenKind::Hyphen).is_some() {
                let to = self.expect(
                    |k| matches!(k, TokenKind::Date(_)),
                    "expected another date after hyphen",
                    Some("date ranges look like {date}-{date}"),
                )?;
                DateItem::Range(from, to)
            } else {
                DateItem::Single(from)
            };

            let preset = self.expect(
                |k| matches!(k, TokenKind::Identifier(_)),
                "expected schedule id after date",
                None,
            )?;
            let name = self.next_if(|k| matches!(k, TokenKind::String(_)));
            self.expect(
                |k| *k == TokenKind::NewLine,
                "expected end of line after calendar entry",
                Some("calendar entries look like {date} {schedule-id} \"Optional Name\""),
            )?;

            items.push(CalendarItem {
                dates,
                preset,
                name,
            });
        }

        Ok(DirectiveItem::Calendar(items))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{source::Source, tokenizer::tokenize};

    fn parse_text(text: &str) -> Result<Vec<Directive>, SpanError> {
        parse(tokenize(&Source::new("t", text)).unwrap())
    }

    #[test]
    fn parses_schedule_file_directives() {
        let directives = parse_text(
            "* repeat 2021/8/8\nweekend\nschedule-a\n\n* calendar\n\
             2024/6/7-2024/8/12 weekend \"Summer\"\n2024/8/19 schedule-a\n",
        )
        .unwrap();
        assert_eq!(directives.len(), 2);

        let DirectiveItem::Repeat(repeat) = &directives[0].item else {
            panic!("expected repeat");
        };
        assert_eq!(repeat.pattern.len(), 2);

        let DirectiveItem::Calendar(calendar) = &directives[1].item else {
            panic!("expected calendar");
        };
        assert!(matches!(calendar[0].dates, DateItem::Range(..)));
        assert_eq!(calendar[0].name.as_ref().unwrap().lexeme, "\"Summer\"");
        assert!(matches!(calendar[1].dates, DateItem::Single(..)));
        assert!(calendar[1].name.is_none());
    }

    #[test]
    fn parses_school_file_directives() {
        let directives = parse_text(
            "* periods\nPeriod 1\n\n* schedule weekend \"Weekend\"\n\n\
             * schedule a \"A\"\n8:00 Period 1\n9:00 Free\n",
        )
        .unwrap();
        let DirectiveItem::Schedule(weekend) = &directives[1].item else {
            panic!("expected schedule");
        };
        assert!(weekend.events.is_empty());
        let DirectiveItem::Schedule(a) = &directives[2].item else {
            panic!("expected schedule");
        };
        assert_eq!(a.events.len(), 2);
    }

    #[test]
    fn errors() {
        let message = |text: &str| parse_text(text).unwrap_err().message;
        assert_eq!(message("weekend\n"), "unexpected token");
        assert_eq!(message("* weekend\n"), "invalid directive name");
        assert_eq!(
            message("* repeat weekend\n"),
            "expected date after repeat directive"
        );
        assert_eq!(
            message("* repeat 2021/1/1 a\n"),
            "expected newline after directive header"
        );
        assert_eq!(
            message("* calendar\n2024/1/1-a\n"),
            "expected another date after hyphen"
        );
        assert_eq!(
            message("* calendar\n2024/1/1 \"x\"\n"),
            "expected schedule id after date"
        );
        assert_eq!(
            message("* calendar\n2024/1/1 a b\n"),
            "expected end of line after calendar entry"
        );
        assert_eq!(
            message("* schedule \"A\"\n"),
            "expected schedule id after schedule directive"
        );
        assert_eq!(
            message("* schedule a\n"),
            "expected human-readable name after schedule id"
        );
    }
}
