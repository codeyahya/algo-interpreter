use super::{Span, Token, TokenKind};
use crate::diagnostics::Diagnostic;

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
        let mut tokens = Vec::new();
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
                '#' => self.simple(TokenKind::NotEqual, "#"),
                '+' => self.simple(TokenKind::Plus, "+"),
                '-' => self.simple(TokenKind::Minus, "-"),
                '*' => self.simple(TokenKind::Star, "*"),
                '^' => self.simple(TokenKind::Caret, "^"),
                '/' => self.simple(TokenKind::Slash, "/"),
                '%' => self.simple(TokenKind::Percent, "%"),
                '=' => self.lex_equal(),
                '(' => self.simple(TokenKind::LeftParen, "("),
                ')' => self.simple(TokenKind::RightParen, ")"),
                ':' => self.simple(TokenKind::Colon, ":"),
                ',' => self.simple(TokenKind::Comma, ","),
                '[' => self.simple(TokenKind::LeftBracket, "["),
                ']' => self.simple(TokenKind::RightBracket, "]"),
                '.' => self.simple(TokenKind::Dot, "."),
                ';' => self.simple(TokenKind::Semicolon, ";"),
                '<' => self.lex_less()?,
                '>' => self.lex_greater(),
                '"' | '\'' => self.lex_quoted(c)?,
                c if c.is_ascii_digit() => self.lex_number()?,
                c if c.is_alphabetic() || c == '_' => self.lex_identifier(),
                _ => {
                    return Err(Diagnostic::lexer(
                        format!("Unexpected character '{}'", c),
                        Span::new(start, start + c.len_utf8()),
                    ));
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
        Ok(tokens)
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
