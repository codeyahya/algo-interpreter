use crate::lexer::Span;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub category: &'static str,
    pub message: String,
    pub span: Span,
    pub filename: Option<String>,
}

impl Diagnostic {
    pub fn lexer(message: impl Into<String>, span: Span) -> Self {
        Self {
            category: "Lexical error",
            message: message.into(),
            span,
            filename: None,
        }
    }
    pub fn parser(message: impl Into<String>, span: Span) -> Self {
        Self {
            category: "Syntax error",
            message: message.into(),
            span,
            filename: None,
        }
    }
    pub fn runtime(message: impl Into<String>, span: Span) -> Self {
        Self {
            category: "Runtime error",
            message: message.into(),
            span,
            filename: None,
        }
    }
    pub fn type_error(message: impl Into<String>, span: Span) -> Self {
        Self {
            category: "Type error",
            message: message.into(),
            span,
            filename: None,
        }
    }
    pub fn import(message: impl Into<String>, span: Span) -> Self {
        Self {
            category: "Import error",
            message: message.into(),
            span,
            filename: None,
        }
    }

    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    pub fn is_catchable_runtime(&self) -> bool {
        matches!(self.category, "Runtime error" | "Type error")
    }

    pub fn render(&self, source: &str) -> String {
        let line = source[..self.span.start.min(source.len())]
            .chars()
            .filter(|&c| c == '\n')
            .count()
            .saturating_add(1);
        let line_start = source[..self.span.start.min(source.len())]
            .rfind('\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        let column = self.span.start.saturating_sub(line_start) + 1;
        let source_line = source.lines().nth(line - 1).unwrap_or("");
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
