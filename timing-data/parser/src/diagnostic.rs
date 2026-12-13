use std::fmt::{self, Write as _};

use crate::source::Source;

/// A range of characters in a source, inclusive of both ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// The end of the file, for errors about something missing.
    pub fn eof() -> Self {
        Self::new(usize::MAX, usize::MAX)
    }
}

/// An error at a position in a source that has not yet been tied to the file.
///
/// The parsing stages produce these; [`SpanError::locate`] turns one into a
/// [`Diagnostic`] once it is known which file it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpanError {
    pub span: Span,
    pub message: String,
    pub hint: Option<String>,
}

impl SpanError {
    pub fn new(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            message: message.into(),
            hint: None,
        }
    }

    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn locate(self, source: &Source) -> Diagnostic {
        let (line, column) = source.line_col(self.span.start);
        let line_text = source.line_text(line);
        // Underline to the end of the span, staying on the first line of it.
        let line_len = line_text.chars().count();
        let (end_line, end_col) = source.line_col(self.span.end);
        let end_column = if end_line == line {
            end_col.min(line_len)
        } else {
            line_len
        }
        .max(column);

        Diagnostic {
            file: source.name().to_owned(),
            line,
            column,
            width: end_column - column + 1,
            line_text,
            message: self.message,
            hint: self.hint,
        }
    }
}

/// A problem found in a data file, with the context needed to show where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub file: String,
    /// 1-based line number.
    pub line: usize,
    /// 1-based column of the first character at fault.
    pub column: usize,
    /// How many characters, starting at `column`, are at fault.
    pub width: usize,
    /// The full text of the offending line.
    pub line_text: String,
    pub message: String,
    pub hint: Option<String>,
}

impl Diagnostic {
    /// Formats the diagnostic for a terminal, with ANSI colors if `color` is set.
    pub fn render(&self, color: bool) -> String {
        let style = |code: &str, text: &str| {
            if color {
                format!("\x1b[{code}m{text}\x1b[0m")
            } else {
                text.to_owned()
            }
        };

        let gutter = format!("{:>4} | ", self.line);
        let mut out = String::new();
        // Writing to a String cannot fail.
        let _ = writeln!(
            out,
            "{}: {}",
            style("1;31", "error"),
            style("1", &self.message)
        );
        let _ = writeln!(out, "  --> {}:{}:{}", self.file, self.line, self.column);
        let _ = writeln!(out, "{}{}", style("1;34", &gutter), self.line_text);
        let _ = writeln!(
            out,
            "{}{}",
            " ".repeat(gutter.len() + self.column - 1),
            style("1;31", &"^".repeat(self.width))
        );
        if let Some(hint) = &self.hint {
            let _ = writeln!(out, "  {}: {hint}", style("1", "hint"));
        }
        out
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render(false))
    }
}

impl std::error::Error for Diagnostic {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_location_and_hint() {
        let source = Source::new("data/x/schedule.txt", "* calendar\n23/1/2 weekend\n");
        let diagnostic = SpanError::new(Span::new(11, 16), "invalid date")
            .hint("expected format: YYYY/MM/DD")
            .locate(&source);

        assert_eq!(
            diagnostic.to_string(),
            "error: invalid date\n  \
             --> data/x/schedule.txt:2:1\n   \
             2 | 23/1/2 weekend\n       \
             ^^^^^^\n  \
             hint: expected format: YYYY/MM/DD\n"
        );
    }

    #[test]
    fn end_of_file_points_past_last_line() {
        let source = Source::new("f", "* periods\nA\n");
        let diagnostic = SpanError::new(Span::eof(), "missing").locate(&source);
        assert_eq!(
            (diagnostic.line, diagnostic.column, diagnostic.width),
            (2, 2, 1)
        );
    }
}
