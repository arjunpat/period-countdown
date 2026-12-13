use std::{fs, io, path::Path};

/// The text of one data file, plus the line index needed to report positions.
///
/// Text is stored as characters rather than bytes, so offsets line up with the
/// columns an editor shows, even for non-ASCII text.
#[derive(Debug, Clone)]
pub struct Source {
    name: String,
    chars: Vec<char>,
    /// Offset of the first character of each line.
    line_starts: Vec<usize>,
}

impl Source {
    /// Creates a source from text. `name` is used in error messages, usually a path.
    pub fn new(name: impl Into<String>, text: &str) -> Self {
        // Accept Windows line endings; the grammar only knows about '\n'.
        let mut chars: Vec<char> = text.replace("\r\n", "\n").chars().collect();
        // The grammar is line-oriented: ending every file with a newline means
        // the last line ends the same way as all the others.
        if chars.last() != Some(&'\n') {
            chars.push('\n');
        }

        let line_starts = std::iter::once(0)
            .chain(
                chars
                    .iter()
                    .enumerate()
                    .filter(|&(_, &c)| c == '\n')
                    .map(|(i, _)| i + 1),
            )
            .collect();

        Self {
            name: name.into(),
            chars,
            line_starts,
        }
    }

    /// Reads a source from disk.
    pub fn from_file(path: &Path) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        Ok(Self::new(path.display().to_string(), &text))
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn chars(&self) -> &[char] {
        &self.chars
    }

    /// Offset of the final character (always the trailing newline).
    pub(crate) fn last_offset(&self) -> usize {
        self.chars.len() - 1
    }

    /// The 1-based line and column of a character offset.
    pub(crate) fn line_col(&self, offset: usize) -> (usize, usize) {
        let offset = offset.min(self.last_offset());
        let line_idx = match self.line_starts.binary_search(&offset) {
            Ok(idx) => idx,
            Err(idx) => idx - 1,
        };
        (line_idx + 1, offset - self.line_starts[line_idx] + 1)
    }

    /// The text of a 1-based line, without its newline.
    pub(crate) fn line_text(&self, line: usize) -> String {
        self.chars[self.line_starts[line - 1]..]
            .iter()
            .take_while(|&&c| c != '\n')
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_trailing_newline_once() {
        assert_eq!(Source::new("a", "x").chars(), ['x', '\n']);
        assert_eq!(Source::new("a", "x\n").chars(), ['x', '\n']);
    }

    #[test]
    fn normalizes_windows_line_endings() {
        assert_eq!(
            Source::new("a", "x\r\ny\r\n").chars(),
            ['x', '\n', 'y', '\n']
        );
    }

    #[test]
    fn finds_line_and_column() {
        let source = Source::new("a", "ab\ncd\n");
        assert_eq!(source.line_col(0), (1, 1));
        assert_eq!(source.line_col(2), (1, 3)); // the newline ending line 1
        assert_eq!(source.line_col(3), (2, 1));
        assert_eq!(source.line_col(4), (2, 2));
        assert_eq!(source.line_col(usize::MAX), (2, 3));
        assert_eq!(source.line_text(2), "cd");
    }
}
