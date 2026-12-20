//! Reusable conversions between UTF-8 byte offsets and zero-based line/UTF-16 columns.

use crate::lexer::Span;

/// A zero-based source position. Columns count UTF-16 code units, as used by LSP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourcePosition {
    pub line: usize,
    pub character: usize,
}

/// A half-open range in zero-based line/UTF-16 coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceRange {
    pub start: SourcePosition,
    pub end: SourcePosition,
}

/// Precomputed line starts for efficient position conversion within one source document.
///
/// Offsets are UTF-8 byte offsets. CRLF is treated as one line break; positions in either
/// byte of the line break clamp to the preceding line's content end.
#[derive(Debug, Clone)]
pub struct LineIndex {
    source: String,
    line_starts: Vec<usize>,
}

impl LineIndex {
    pub fn new(source: &str) -> Self {
        let mut line_starts = vec![0];
        let bytes = source.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'\n' {
                line_starts.push(i + 1);
            }
            i += 1;
        }
        Self {
            source: source.to_owned(),
            line_starts,
        }
    }

    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// Convert a byte offset to a zero-based line and UTF-16 column.
    /// Out-of-range offsets clamp to EOF; offsets inside a UTF-8 character clamp to its start.
    pub fn byte_to_position(&self, offset: usize) -> SourcePosition {
        let offset = floor_char_boundary(&self.source, offset.min(self.source.len()));
        let line = self
            .line_starts
            .partition_point(|&start| start <= offset)
            .saturating_sub(1);
        let start = self.line_starts[line];
        let content_end = self.line_content_end(line);
        let bounded = offset.min(content_end);
        let character = self.source[start..bounded].encode_utf16().count();
        SourcePosition { line, character }
    }

    /// Convert a zero-based line/UTF-16 position to a byte offset.
    /// Out-of-range lines clamp to the final line; columns clamp to line content end.
    /// A column in the middle of an astral character clamps to that character's start.
    pub fn position_to_byte(&self, position: SourcePosition) -> usize {
        let line = position.line.min(self.line_starts.len().saturating_sub(1));
        let start = self.line_starts[line];
        let end = self.line_content_end(line);
        let mut units = 0;
        for (relative, ch) in self.source[start..end].char_indices() {
            if units >= position.character {
                return start + relative;
            }
            let next = units + ch.len_utf16();
            if position.character < next {
                return start + relative;
            }
            units = next;
        }
        end
    }

    /// Convert a byte-based interpreter span to a position range.
    /// The caller must use the index for the source identified by `span.source_id`.
    pub fn span_to_range(&self, span: Span) -> SourceRange {
        let start = span.start.min(self.source.len());
        let end = span.end.min(self.source.len()).max(start);
        SourceRange {
            start: self.byte_to_position(start),
            end: self.byte_to_position(end),
        }
    }

    /// Return source text for a zero-based line, without its line terminator.
    pub fn line_text(&self, line: usize) -> Option<&str> {
        if line >= self.line_starts.len() {
            return None;
        }
        let start = self.line_starts[line];
        let end = self.line_content_end(line);
        Some(&self.source[start..end])
    }

    fn line_content_end(&self, line: usize) -> usize {
        let start = self.line_starts[line];
        let next = self
            .line_starts
            .get(line + 1)
            .copied()
            .unwrap_or(self.source.len());
        let mut end = next;
        if end > start && self.source.as_bytes()[end - 1] == b'\n' {
            end -= 1;
        }
        if end > start && self.source.as_bytes()[end - 1] == b'\r' {
            end -= 1;
        }
        end
    }
}

fn floor_char_boundary(source: &str, mut offset: usize) -> usize {
    while !source.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(line: usize, character: usize) -> SourcePosition {
        SourcePosition { line, character }
    }

    #[test]
    fn ascii_and_multiple_lines_round_trip() {
        let source = "abc\ndef";
        let index = LineIndex::new(source);
        assert_eq!(index.byte_to_position(2), pos(0, 2));
        assert_eq!(index.byte_to_position(5), pos(1, 1));
        assert_eq!(index.position_to_byte(pos(1, 2)), 6);
        for offset in 0..=source.len() {
            let p = index.byte_to_position(offset);
            assert_eq!(index.position_to_byte(p), offset);
        }
    }

    #[test]
    fn lf_crlf_empty_source_and_empty_lines() {
        let empty = LineIndex::new("");
        assert_eq!(empty.line_count(), 1);
        assert_eq!(empty.position_to_byte(pos(5, 9)), 0);
        assert_eq!(empty.byte_to_position(99), pos(0, 0));

        let lf = LineIndex::new("a\n\nb\n");
        assert_eq!(lf.line_count(), 4);
        assert_eq!(lf.line_text(1), Some(""));
        assert_eq!(lf.line_text(3), Some(""));
        assert_eq!(lf.byte_to_position(2), pos(1, 0));

        let crlf = LineIndex::new("a\r\nb\r\n");
        assert_eq!(crlf.line_count(), 3);
        assert_eq!(crlf.line_text(0), Some("a"));
        assert_eq!(crlf.byte_to_position(1), pos(0, 1));
        assert_eq!(crlf.byte_to_position(2), pos(0, 1));
        assert_eq!(crlf.byte_to_position(3), pos(1, 0));
    }

    #[test]
    fn unicode_bmp_and_astral_utf16_columns() {
        let source = "aé😀z";
        let index = LineIndex::new(source);
        assert_eq!(index.byte_to_position(3), pos(0, 2));
        assert_eq!(index.byte_to_position(source.len()), pos(0, 5));
        assert_eq!(index.position_to_byte(pos(0, 1)), 1);
        assert_eq!(index.position_to_byte(pos(0, 2)), 3);
        assert_eq!(index.position_to_byte(pos(0, 3)), 3);
        assert_eq!(index.position_to_byte(pos(0, 4)), 7);
        assert_eq!(index.position_to_byte(pos(0, 99)), source.len());
        for offset in [0, 1, 3, 7, 8] {
            let p = index.byte_to_position(offset);
            assert_eq!(index.position_to_byte(p), offset);
        }
    }

    #[test]
    fn invalid_offsets_and_positions_clamp_without_panicking() {
        let index = LineIndex::new("é\nx");
        assert_eq!(index.byte_to_position(usize::MAX), pos(1, 1));
        assert_eq!(index.byte_to_position(1), pos(0, 0));
        assert_eq!(index.position_to_byte(pos(usize::MAX, 0)), 3);
        assert_eq!(index.position_to_byte(pos(0, usize::MAX)), 2);
    }

    #[test]
    fn span_range_handles_line_crossing_and_out_of_range() {
        let index = LineIndex::new("ab\ncd");
        assert_eq!(
            index.span_to_range(Span::new(1, 4)),
            SourceRange {
                start: pos(0, 1),
                end: pos(1, 1),
            }
        );
        assert_eq!(
            index.span_to_range(Span::new(99, 100)),
            SourceRange {
                start: pos(1, 2),
                end: pos(1, 2),
            }
        );
    }
}
