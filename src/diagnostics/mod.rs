use crate::lexer::Span;
use crate::source_positions::LineIndex;
use std::fmt;

/// The stage of language processing that produced a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagnosticPhase {
    Lexical,
    Syntactic,
    Semantic,
    Runtime,
    Import,
}

/// Severity independent of any editor protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

/// A related source location, for example the original declaration for a duplicate name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatedInformation {
    pub message: String,
    pub span: Span,
    pub filename: Option<String>,
}

impl RelatedInformation {
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
            filename: None,
        }
    }

    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }
}

/// A language diagnostic with a byte-based primary span and optional editor metadata.
///
/// `span.source_id` identifies the source document within a loaded program. `filename` is
/// retained for existing CLI output. Codes are optional stable identifiers and must not be
/// generated from messages; existing diagnostics remain uncoded until assigned deliberately.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub phase: DiagnosticPhase,
    pub category: &'static str,
    pub message: String,
    pub span: Span,
    pub filename: Option<String>,
    pub severity: DiagnosticSeverity,
    pub code: Option<&'static str>,
    pub related_information: Vec<RelatedInformation>,
}

impl Diagnostic {
    fn new(
        phase: DiagnosticPhase,
        category: &'static str,
        message: impl Into<String>,
        span: Span,
    ) -> Self {
        Self {
            phase,
            category,
            message: message.into(),
            span,
            filename: None,
            severity: DiagnosticSeverity::Error,
            code: None,
            related_information: Vec::new(),
        }
    }

    pub fn lexer(message: impl Into<String>, span: Span) -> Self {
        Self::new(DiagnosticPhase::Lexical, "Lexical error", message, span)
    }

    pub fn parser(message: impl Into<String>, span: Span) -> Self {
        Self::new(DiagnosticPhase::Syntactic, "Syntax error", message, span)
    }

    /// Construct a runtime type error. Static type errors should use `semantic_type_error`.
    pub fn type_error(message: impl Into<String>, span: Span) -> Self {
        Self::new(DiagnosticPhase::Runtime, "Type error", message, span)
    }

    pub fn semantic_type_error(message: impl Into<String>, span: Span) -> Self {
        Self::new(DiagnosticPhase::Semantic, "Type error", message, span)
    }

    pub fn semantic(message: impl Into<String>, span: Span) -> Self {
        Self::new(DiagnosticPhase::Semantic, "Semantic error", message, span)
    }

    pub fn runtime(message: impl Into<String>, span: Span) -> Self {
        Self::new(DiagnosticPhase::Runtime, "Runtime error", message, span)
    }

    pub fn import(message: impl Into<String>, span: Span) -> Self {
        Self::new(DiagnosticPhase::Import, "Import error", message, span)
    }

    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn with_severity(mut self, severity: DiagnosticSeverity) -> Self {
        self.severity = severity;
        self
    }

    pub fn with_code(mut self, code: &'static str) -> Self {
        self.code = Some(code);
        self
    }

    pub fn with_related_information(mut self, information: RelatedInformation) -> Self {
        self.related_information.push(information);
        self
    }

    pub fn is_catchable_runtime(&self) -> bool {
        self.phase == DiagnosticPhase::Runtime
            && matches!(self.category, "Runtime error" | "Type error")
    }

    pub fn render(&self, source: &str) -> String {
        let index = LineIndex::new(source);
        self.render_with_index(&index)
    }

    pub fn render_with_index(&self, index: &LineIndex) -> String {
        let position = index.byte_to_position(self.span.start);
        let line = position.line + 1;
        let column = position.character + 1;
        let source_line = index.line_text(position.line).unwrap_or("");
        let location = match &self.filename {
            Some(name) => format!("{}:{}:{}", name, line, column),
            None => format!("{}:{}", line, column),
        };
        format!(
            "{}: {} ({})\n  |\n{} | {}\n  | {}",
            location,
            self.message,
            self.category,
            line,
            source_line,
            " ".repeat(column + 2) + "^"
        )
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.category, self.message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructors_preserve_phase_category_message_and_primary_span() {
        let span = Span {
            start: 3,
            end: 8,
            source_id: 4,
        };
        let diagnostic = Diagnostic::parser("Expected expression", span);
        assert_eq!(diagnostic.phase, DiagnosticPhase::Syntactic);
        assert_eq!(diagnostic.category, "Syntax error");
        assert_eq!(diagnostic.message, "Expected expression");
        assert_eq!(diagnostic.span, span);
        assert_eq!(diagnostic.severity, DiagnosticSeverity::Error);
        assert!(diagnostic.code.is_none());
        assert!(diagnostic.related_information.is_empty());
    }

    #[test]
    fn optional_metadata_and_stable_code_are_preserved() {
        let related_span = Span {
            start: 1,
            end: 5,
            source_id: 2,
        };
        let diagnostic = Diagnostic::semantic("Duplicate declaration", Span::new(9, 12))
            .with_severity(DiagnosticSeverity::Warning)
            .with_code("ALGO-S001")
            .with_related_information(
                RelatedInformation::new("Original declaration", related_span)
                    .with_filename("lib.algo"),
            );
        assert_eq!(diagnostic.severity, DiagnosticSeverity::Warning);
        assert_eq!(diagnostic.code, Some("ALGO-S001"));
        assert_eq!(diagnostic.related_information[0].span, related_span);
        assert_eq!(
            diagnostic.related_information[0].filename.as_deref(),
            Some("lib.algo")
        );
        assert!(
            Diagnostic::runtime("failure", Span::new(0, 0))
                .filename
                .is_none()
        );
    }

    #[test]
    fn source_identity_is_kept_for_primary_and_related_locations() {
        let primary = Span {
            start: 2,
            end: 4,
            source_id: 1,
        };
        let related = Span {
            start: 6,
            end: 9,
            source_id: 0,
        };
        let diagnostic = Diagnostic::semantic_type_error("Type mismatch", primary)
            .with_filename("main.algo")
            .with_related_information(RelatedInformation::new("Declared here", related));
        assert_eq!(diagnostic.span.source_id, 1);
        assert_eq!(diagnostic.filename.as_deref(), Some("main.algo"));
        assert_eq!(diagnostic.related_information[0].span.source_id, 0);
    }

    #[test]
    fn phase_controls_runtime_catchability_without_changing_messages() {
        let runtime = Diagnostic::type_error("Expected entier", Span::new(0, 1));
        let semantic = Diagnostic::semantic_type_error("Expected entier", Span::new(0, 1));
        assert!(runtime.is_catchable_runtime());
        assert!(!semantic.is_catchable_runtime());
        assert_eq!(runtime.category, semantic.category);
        assert_eq!(runtime.message, semantic.message);
    }

    #[test]
    fn render_uses_line_index_utf16_positions_and_keeps_cli_format() {
        let diagnostic = Diagnostic::parser("Bad token", Span::new("a😀".len(), "a😀".len() + 1))
            .with_filename("sample.algo");
        let index = LineIndex::new("a😀x\r\nnext");
        assert_eq!(
            diagnostic.render_with_index(&index),
            "sample.algo:1:4: Bad token (Syntax error)\n  |\n1 | a😀x\n  |       ^"
        );
    }
}
