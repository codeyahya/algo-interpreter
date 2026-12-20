use super::{Span, Token, TokenKind};
use crate::diagnostics::Diagnostic;

/// Tokens and diagnostics produced by one complete lexical scan.
///
/// Recovered tokens may have gaps where invalid characters or unsupported operators were
/// skipped. Callers must not pass them to the current parser when `diagnostics` is non-empty;
/// parser recovery is not implemented. The legacy `tokenize` API remains fail-fast.
#[derive(Debug, Clone, PartialEq)]
pub struct LexOutput {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
}

pub struct Lexer<'a> {
    source: &'a str,
    chars: Vec<(usize, char)>,
    index: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            chars: source.char_indices().collect(),
            index: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.index).map(|(_, c)| *c)
    }
    fn advance(&mut self) -> Option<char> {
        let result = self.chars.get(self.index).map(|(_, c)| *c);
        self.index += 1;
        result
    }
    fn position(&self) -> usize {
        self.chars
            .get(self.index)
            .map(|(p, _)| *p)
            .unwrap_or(self.source.len())
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, Diagnostic> {
        let output = self.scan(false);
        if let Some(diagnostic) = output.diagnostics.into_iter().next() {
            Err(diagnostic)
        } else {
            Ok(output.tokens)
        }
    }

    /// Scan the complete source, keeping valid tokens and collecting recoverable diagnostics.
    /// Invalid characters are consumed one Unicode scalar at a time. Unterminated quoted
    /// literals consume through EOF because their contents cannot be safely tokenized further.
    pub fn tokenize_recovering(&mut self) -> LexOutput {
        self.scan(true)
    }

    fn scan(&mut self, recover: bool) -> LexOutput {
        let mut tokens = Vec::new();
        let mut diagnostics = Vec::new();
        let mut parenthesis_depth = 0usize;
        while let Some(c) = self.peek() {
            if c.is_whitespace() && c != '\n' {
                self.advance();
                continue;
            }
            if c == '\n' {
                let start = self.position();
                self.advance();
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    text: "\n".into(),
                    span: Span::new(start, start + 1),
                });
                continue;
            }
            if c == '/' && self.chars.get(self.index + 1).map(|(_, c)| *c) == Some('/') {
                let start = self.position();
                while let Some(ch) = self.advance() {
                    if ch == '\n' {
                        break;
                    }
                }
                let end = self.position();
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    text: "\n".into(),
                    span: Span::new(start, end),
                });
                continue;
            }
            if c == '#' && !Self::is_hash_operator(&tokens, parenthesis_depth) {
                let start = self.position();
                while let Some(ch) = self.advance() {
                    if ch == '\n' {
                        break;
                    }
                }
                let end = self.position();
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    text: "\n".into(),
                    span: Span::new(start, end),
                });
                continue;
            }
            let start = self.position();
            let token = match c {
                '#' => Ok(self.simple(TokenKind::NotEqual, "#")),
                '+' => Ok(self.simple(TokenKind::Plus, "+")),
                '-' => Ok(self.simple(TokenKind::Minus, "-")),
                '*' => Ok(self.simple(TokenKind::Star, "*")),
                '^' => Ok(self.simple(TokenKind::Caret, "^")),
                '/' => Ok(self.simple(TokenKind::Slash, "/")),
                '%' => Ok(self.simple(TokenKind::Percent, "%")),
                '=' => Ok(self.lex_equal()),
                '(' => Ok(self.simple(TokenKind::LeftParen, "(")),
                ')' => Ok(self.simple(TokenKind::RightParen, ")")),
                ':' => Ok(self.simple(TokenKind::Colon, ":")),
                ',' => Ok(self.simple(TokenKind::Comma, ",")),
                '[' => Ok(self.simple(TokenKind::LeftBracket, "[")),
                ']' => Ok(self.simple(TokenKind::RightBracket, "]")),
                '.' => Ok(self.simple(TokenKind::Dot, ".")),
                ';' => Ok(self.simple(TokenKind::Semicolon, ";")),
                '<' => self.lex_less(),
                '>' => Ok(self.lex_greater()),
                '"' | '\'' => self.lex_quoted(c),
                c if c.is_ascii_digit() => self.lex_number(),
                c if c.is_alphabetic() || c == '_' => Ok(self.lex_identifier()),
                _ => {
                    let diagnostic = Diagnostic::lexer(
                        format!("Unexpected character '{}'", c),
                        Span::new(start, start + c.len_utf8()),
                    );
                    if recover {
                        self.advance();
                    }
                    diagnostics.push(diagnostic);
                    if recover {
                        continue;
                    }
                    break;
                }
            };
            let token = match token {
                Ok(token) => token,
                Err(diagnostic) => {
                    diagnostics.push(diagnostic);
                    if recover {
                        continue;
                    }
                    break;
                }
            };
            match token.kind {
                TokenKind::LeftParen => parenthesis_depth += 1,
                TokenKind::RightParen => parenthesis_depth = parenthesis_depth.saturating_sub(1),
                _ => {}
            }
            tokens.push(token);
        }
        tokens.push(Token {
            kind: TokenKind::EndOfFile,
            text: String::new(),
            span: Span::new(self.source.len(), self.source.len()),
        });
        LexOutput {
            tokens,
            diagnostics,
        }
    }

    fn is_hash_operator(tokens: &[Token], parenthesis_depth: usize) -> bool {
        let line_start = tokens
            .iter()
            .rposition(|token| token.kind == TokenKind::Newline)
            .map(|index| index + 1)
            .unwrap_or(0);
        let line = &tokens[line_start..];
        let Some(first) = line.first() else {
            return false;
        };
        if parenthesis_depth > 0 {
            return true;
        }
        if first.text.eq_ignore_ascii_case("SI")
            || first.text.eq_ignore_ascii_case("TANTQUE")
            || first.text.eq_ignore_ascii_case("JUSQUA")
            || first.text.eq_ignore_ascii_case("JUSQU'A")
        {
            return !line.iter().any(|token| {
                token.text.eq_ignore_ascii_case("ALORS") || token.text.eq_ignore_ascii_case("FAIRE")
            });
        }
        false
    }

    fn simple(&mut self, kind: TokenKind, text: &str) -> Token {
        let start = self.position();
        self.advance();
        Token {
            kind,
            text: text.into(),
            span: Span::new(start, self.position()),
        }
    }
    fn lex_equal(&mut self) -> Token {
        let start = self.position();
        self.advance();
        if self.peek() == Some('=') {
            self.advance();
            Token {
                kind: TokenKind::EqualEqual,
                text: "==".into(),
                span: Span::new(start, self.position()),
            }
        } else {
            Token {
                kind: TokenKind::Equal,
                text: "=".into(),
                span: Span::new(start, self.position()),
            }
        }
    }
    fn lex_less(&mut self) -> Result<Token, Diagnostic> {
        let start = self.position();
        self.advance();
        if self.peek() == Some('=') {
            self.advance();
            Ok(Token {
                kind: TokenKind::LessEqual,
                text: "<=".into(),
                span: Span::new(start, self.position()),
            })
        } else if self.peek() == Some('>') {
            self.advance();
            Err(Diagnostic::parser(
                "The '<>' operator is not supported; use '#' for not equal",
                Span::new(start, self.position()),
            ))
        } else {
            Ok(Token {
                kind: TokenKind::Less,
                text: "<".into(),
                span: Span::new(start, self.position()),
            })
        }
    }
    fn lex_greater(&mut self) -> Token {
        let start = self.position();
        self.advance();
        if self.peek() == Some('=') {
            self.advance();
            Token {
                kind: TokenKind::GreaterEqual,
                text: ">=".into(),
                span: Span::new(start, self.position()),
            }
        } else {
            Token {
                kind: TokenKind::Greater,
                text: ">".into(),
                span: Span::new(start, self.position()),
            }
        }
    }
    fn lex_identifier(&mut self) -> Token {
        let start = self.position();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' || c == '\'' {
                self.advance();
            } else {
                break;
            }
        }
        let text = self.source[start..self.position()].to_string();
        let upper = text.to_ascii_uppercase();
        let kind = if matches!(
            upper.as_str(),
            "ALGORITHME"
                | "TYPES"
                | "VARIABLES"
                | "DEBUT"
                | "FIN"
                | "SI"
                | "ALORS"
                | "SINON"
                | "Finsi"
                | "FINSI"
                | "POUR"
                | "FAIRE"
                | "TABLEAU"
                | "FINPOUR"
                | "TANTQUE"
                | "FINTANTQUE"
                | "REPETER"
                | "JUSQUA"
                | "JUSQU'A"
                | "ECRIRE"
                | "LIRE"
                | "VRAI"
                | "FAUX"
                | "DIV"
                | "MOD"
                | "ET"
                | "OU"
                | "NON"
                | "ENTIER"
                | "REEL"
                | "CHAINE"
                | "BOOLEEN"
                | "CARACTERE"
                | "FICHIER"
                | "BINAIRE"
                | "STRUCT"
                | "FINSTRUCT"
                | "OUVRIR"
                | "FERMER"
                | "EOF"
                | "LIRE_LIGNE"
                | "PROCEDURE"
                | "FONCTION"
                | "FINPROCEDURE"
                | "FINFONCTION"
                | "VAR"
                | "CONSTANTES"
                | "SELON"
                | "FINSELON"
                | "IMPORTER"
                | "ESSAYER"
                | "ATTRAPER"
                | "FINALEMENT"
                | "FINESSAYER"
        ) {
            TokenKind::Keyword
        } else {
            TokenKind::Identifier
        };
        Token {
            kind,
            text,
            span: Span::new(start, self.position()),
        }
    }
    fn lex_number(&mut self) -> Result<Token, Diagnostic> {
        let start = self.position();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                self.advance();
            } else {
                break;
            }
        }
        if self.peek() == Some('.') && self.chars.get(self.index + 1).map(|(_, c)| *c) != Some('.')
        {
            self.advance();
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    self.advance();
                } else {
                    break;
                }
            }
            Ok(Token {
                kind: TokenKind::Real,
                text: self.source[start..self.position()].into(),
                span: Span::new(start, self.position()),
            })
        } else {
            Ok(Token {
                kind: TokenKind::Integer,
                text: self.source[start..self.position()].into(),
                span: Span::new(start, self.position()),
            })
        }
    }
    fn lex_quoted(&mut self, quote: char) -> Result<Token, Diagnostic> {
        let start = self.position();
        self.advance();
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if c == quote {
                self.advance();
                return Ok(Token {
                    kind: if text.chars().count() == 1 {
                        TokenKind::Character
                    } else {
                        TokenKind::String
                    },
                    text,
                    span: Span::new(start, self.position()),
                });
            }
            if c == '\\' {
                self.advance();
                if let Some(escaped) = self.advance() {
                    text.push(match escaped {
                        'n' => '\n',
                        't' => '\t',
                        '\\' => '\\',
                        '\'' => '\'',
                        '"' => '"',
                        _ => escaped,
                    });
                }
            } else {
                text.push(c);
                self.advance();
            }
        }
        Err(Diagnostic::lexer(
            "Unterminated quoted literal",
            Span::new(start, self.position()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::DiagnosticPhase;

    fn recover(source: &str) -> LexOutput {
        Lexer::new(source).tokenize_recovering()
    }

    #[test]
    fn recovering_scan_collects_independent_errors_and_keeps_surrounding_tokens() {
        let output = recover("avant $ milieu @ apres");
        let identifiers: Vec<_> = output
            .tokens
            .iter()
            .filter(|token| token.kind == TokenKind::Identifier)
            .map(|token| token.text.as_str())
            .collect();
        assert_eq!(identifiers, ["avant", "milieu", "apres"]);
        assert_eq!(output.diagnostics.len(), 2);
        assert_eq!(output.diagnostics[0].message, "Unexpected character '$'");
        assert_eq!(output.diagnostics[0].span, Span::new(6, 7));
        assert_eq!(output.diagnostics[1].message, "Unexpected character '@'");
        assert_eq!(output.diagnostics[1].span, Span::new(15, 16));
        assert!(
            output
                .diagnostics
                .iter()
                .all(|diagnostic| diagnostic.phase == DiagnosticPhase::Lexical)
        );
        assert_eq!(output.tokens.last().unwrap().kind, TokenKind::EndOfFile);
    }

    #[test]
    fn unexpected_unicode_character_has_utf8_byte_span_and_scan_continues() {
        let source = "é 💥 fin";
        let output = recover(source);
        assert_eq!(output.diagnostics.len(), 1);
        assert_eq!(output.diagnostics[0].span, Span::new(3, 7));
        assert_eq!(
            &source[output.diagnostics[0].span.start..output.diagnostics[0].span.end],
            "💥"
        );
        assert_eq!(output.tokens[0].text, "é");
        assert_eq!(output.tokens[1].text, "fin");
    }

    #[test]
    fn unterminated_quoted_literal_reports_once_and_consumes_to_eof() {
        let source = "avant \"unfinished";
        let output = recover(source);
        assert_eq!(output.diagnostics.len(), 1);
        let diagnostic = &output.diagnostics[0];
        assert_eq!(diagnostic.message, "Unterminated quoted literal");
        assert_eq!(diagnostic.span, Span::new(6, source.len()));
        assert_eq!(diagnostic.phase, DiagnosticPhase::Lexical);
        assert_eq!(output.tokens[0].text, "avant");
        assert_eq!(output.tokens.last().unwrap().kind, TokenKind::EndOfFile);
    }

    #[test]
    fn invalid_characters_adjacent_to_tokens_are_consumed_one_at_a_time() {
        let output = recover("x$y%@z");
        let values: Vec<_> = output
            .tokens
            .iter()
            .filter(|token| token.kind == TokenKind::Identifier)
            .map(|token| token.text.as_str())
            .collect();
        assert_eq!(values, ["x", "y", "z"]);
        assert_eq!(output.diagnostics.len(), 2);
        assert_eq!(
            output
                .diagnostics
                .iter()
                .map(|diagnostic| diagnostic.span)
                .collect::<Vec<_>>(),
            [Span::new(1, 2), Span::new(4, 5)]
        );
    }

    #[test]
    fn incomplete_and_empty_sources_terminate_and_keep_existing_literal_rules() {
        let empty = recover("");
        assert!(empty.diagnostics.is_empty());
        assert_eq!(empty.tokens.len(), 1);
        assert_eq!(empty.tokens[0].kind, TokenKind::EndOfFile);

        let incomplete = recover("42.");
        assert!(incomplete.diagnostics.is_empty());
        assert_eq!(incomplete.tokens[0].kind, TokenKind::Real);
        assert_eq!(incomplete.tokens[0].text, "42.");

        // Unknown escapes are currently accepted by the language and stay so here.
        let escaped = recover("\"bad\\q\" next");
        assert!(escaped.diagnostics.is_empty());
        assert_eq!(escaped.tokens[0].kind, TokenKind::String);
        assert_eq!(escaped.tokens[0].text, "badq");
    }

    #[test]
    fn recovery_makes_progress_for_each_invalid_character() {
        let output = recover("$%@!");
        assert_eq!(output.diagnostics.len(), 3);
        assert_eq!(output.diagnostics[0].span.start, 0);
        assert_eq!(output.diagnostics[2].span.end, 4);
        assert!(
            output
                .diagnostics
                .windows(2)
                .all(|pair| pair[0].span.end <= pair[1].span.start)
        );
    }

    #[test]
    fn valid_input_produces_the_same_tokens_through_both_apis() {
        let source = "Algorithme Test\nDebut\nEcrire(\"ok\\n\", 12.5) // note\nFin";
        let strict = Lexer::new(source).tokenize().unwrap();
        let recovered = recover(source);
        assert!(recovered.diagnostics.is_empty());
        assert_eq!(recovered.tokens, strict);
    }

    #[test]
    fn unsupported_operator_keeps_legacy_syntax_diagnostic_and_recovers_after_it() {
        let output = recover("a <> b");
        assert_eq!(output.diagnostics.len(), 1);
        assert_eq!(output.diagnostics[0].category, "Syntax error");
        assert_eq!(
            output.diagnostics[0].message,
            "The '<>' operator is not supported; use '#' for not equal"
        );
        assert_eq!(output.diagnostics[0].span, Span::new(2, 4));
        assert!(output.tokens.iter().any(|token| token.text == "b"));
    }
}
