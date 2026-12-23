//! Parser and declaration model for native Algo interface headers (`.algoxh`).
//! This module is independent of the executable Algo parser and runtime.
use crate::{diagnostics::Diagnostic, lexer::Span};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Header {
    pub library: Option<Spanned<String>>,
    pub declarations: Vec<Declaration>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Declaration {
    Type(Named),
    Constant(Constant),
    Function(Function),
    Procedure(Procedure),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub name: String,
    pub span: Span,
    pub documentation: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Constant {
    pub name: String,
    pub span: Span,
    pub documentation: Option<String>,
    pub ty: Type,
    pub value: Literal,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub span: Span,
    pub documentation: Option<String>,
    pub parameters: Vec<Parameter>,
    pub return_type: Type,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Procedure {
    pub name: String,
    pub span: Span,
    pub documentation: Option<String>,
    pub parameters: Vec<Parameter>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub span: Span,
    pub ty: Type,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    String,
    Int,
    Float,
    Double,
    Boolean,
    Character,
    Custom(String),
}
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Integer(i64),
    Float(f64),
    String(String),
    Character(char),
    Boolean(bool),
}
#[derive(Debug, Clone, PartialEq)]
pub struct ParseOutput {
    pub header: Header,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, PartialEq)]
struct Tok {
    s: String,
    span: Span,
    kind: K,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum K {
    Id,
    Int,
    Real,
    Str,
    Char,
    Sym,
    Newline,
    Eof,
}

/// Parse and validate a complete `.algoxh` declaration file without loading native code.
pub fn parse(source: &str) -> ParseOutput {
    let (tokens, mut diagnostics) = lex(source);
    let mut p = P {
        t: tokens,
        i: 0,
        header: Header {
            library: None,
            declarations: vec![],
        },
        diagnostics: vec![],
        docs: vec![],
    };
    p.file();
    diagnostics.append(&mut p.diagnostics);
    validate(&p.header, &mut diagnostics);
    ParseOutput {
        header: p.header,
        diagnostics,
    }
}
impl Header {
    pub fn binding_id(&self, name: &str) -> Option<String> {
        self.library
            .as_ref()
            .map(|l| format!("{}.{}", l.value, name))
    }
}
fn pascal(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(|x| x.is_ascii_uppercase()) && c.all(|x| x.is_ascii_alphanumeric())
}
fn lex(s: &str) -> (Vec<Tok>, Vec<Diagnostic>) {
    let b = s.as_bytes();
    let (mut i, mut out, mut ds) = (0, Vec::new(), Vec::new());
    while i < b.len() {
        let st = i;
        let ch = b[i] as char;
        if ch == ' ' || ch == '\t' || ch == '\r' {
            i += 1;
            continue;
        }
        if ch == '\n' {
            i += 1;
            out.push(Tok {
                s: "\n".into(),
                span: Span::new(st, i),
                kind: K::Newline,
            });
            continue;
        }
        if ch == '/' && b.get(i + 1) == Some(&b'/') {
            let doc = b.get(i + 2) == Some(&b'/');
            i += if doc { 3 } else { 2 };
            while i < b.len() && b[i] != b'\n' {
                i += 1
            }
            if doc {
                out.push(Tok {
                    s: s[st..i].trim_start_matches("///").trim().into(),
                    span: Span::new(st, i),
                    kind: K::Sym,
                })
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            i += 1;
            while i < b.len() && b[i] as char != ch {
                if b[i] == b'\\' {
                    i += 1
                }
                i += 1
            }
            if i < b.len() {
                i += 1
            } else {
                ds.push(
                    Diagnostic::parser("Unterminated literal", Span::new(st, i))
                        .with_code("ALGOXH-P001"),
                )
            }
            let kind = if ch == '"' { K::Str } else { K::Char };
            out.push(Tok {
                s: s[st..i].into(),
                span: Span::new(st, i),
                kind,
            });
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            i += 1;
            while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1
            }
            out.push(Tok {
                s: s[st..i].into(),
                span: Span::new(st, i),
                kind: K::Id,
            });
            continue;
        }
        if ch.is_ascii_digit() {
            i += 1;
            while i < b.len() && ((b[i] as char).is_ascii_digit() || b[i] == b'.') {
                i += 1
            }
            let real = s[st..i].contains('.');
            out.push(Tok {
                s: s[st..i].into(),
                span: Span::new(st, i),
                kind: if real { K::Real } else { K::Int },
            });
            continue;
        }
        i += 1;
        out.push(Tok {
            s: s[st..i].into(),
            span: Span::new(st, i),
            kind: K::Sym,
        });
    }
    out.push(Tok {
        s: "".into(),
        span: Span::new(s.len(), s.len()),
        kind: K::Eof,
    });
    (out, ds)
}
struct P {
    t: Vec<Tok>,
    i: usize,
    header: Header,
    diagnostics: Vec<Diagnostic>,
    docs: Vec<String>,
}
impl P {
    fn cur(&self) -> &Tok {
        &self.t[self.i]
    }
    fn bump(&mut self) -> Tok {
        let x = self.cur().clone();
        if x.kind != K::Eof {
            self.i += 1
        }
        x
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.cur().s.eq_ignore_ascii_case(s) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn err(&mut self, m: &str) {
        let span = self.cur().span;
        self.diagnostics
            .push(Diagnostic::parser(m, span).with_code("ALGOXH-P002"));
    }
    fn skip(&mut self) {
        while self.cur().kind == K::Newline {
            self.bump();
        }
    }
    fn file(&mut self) {
        while self.cur().kind != K::Eof {
            if self.cur().kind == K::Newline {
                self.bump();
                continue;
            }
            if self.cur().kind == K::Sym {
                let doc = self.bump().s;
                self.docs.push(doc);
                continue;
            }
            let kw = self.bump();
            let documentation = std::mem::take(&mut self.docs);
            if kw.s.eq_ignore_ascii_case("library") && !self.header.declarations.is_empty() {
                self.diagnostics.push(
                    Diagnostic::parser("Library declaration must be first", kw.span)
                        .with_code("ALGOXH-V006"),
                );
            }
            match kw.s.to_ascii_lowercase().as_str() {
                "library" => {
                    let Some(t) = self.name() else { continue };
                    if self.header.library.is_some() {
                        self.diagnostics.push(
                            Diagnostic::parser("Duplicate library declaration", kw.span)
                                .with_code("ALGOXH-V001"),
                        )
                    } else {
                        self.header.library = Some(Spanned {
                            value: t.s,
                            span: t.span,
                        })
                    }
                }
                "type" => {
                    if let Some(n) = self.name() {
                        if self.cur().kind != K::Newline && self.cur().kind != K::Eof {
                            self.err("Unexpected tokens after type declaration");
                            self.recover();
                            continue;
                        }
                        self.header.declarations.push(Declaration::Type(Named {
                            name: n.s,
                            span: Span::new(n.span.start, n.span.end),
                            documentation: docs_text(documentation),
                        }))
                    }
                }
                "const" => self.constant(docs_text(documentation), kw.span.start),
                "function" => self.function(docs_text(documentation), kw.span.start),
                "procedure" => self.procedure(docs_text(documentation), kw.span.start),
                _ => {
                    self.diagnostics.push(
                        Diagnostic::parser(
                            "Expected library, type, const, function, or procedure",
                            kw.span,
                        )
                        .with_code("ALGOXH-P003"),
                    );
                    self.recover()
                }
            }
            self.recover_line();
        }
    }
    fn name(&mut self) -> Option<Tok> {
        if self.cur().kind == K::Id {
            Some(self.bump())
        } else {
            self.err("Expected identifier");
            self.recover();
            None
        }
    }
    fn ty(&mut self) -> Option<Type> {
        let t = self.name()?;
        Some(match t.s.as_str() {
            "string" => Type::String,
            "int" => Type::Int,
            "float" => Type::Float,
            "double" => Type::Double,
            "boolean" => Type::Boolean,
            "character" => Type::Character,
            _ => Type::Custom(t.s),
        })
    }
    fn constant(&mut self, documentation: Option<String>, _start: usize) {
        let Some(n) = self.name() else { return };
        let name_start = n.span.start;
        if !self.eat(":") {
            self.err("Expected ':' and constant type");
            return;
        }
        let Some(ty) = self.ty() else { return };
        if !self.eat("=") {
            self.err("Expected constant initializer");
            return;
        }
        let negative = self.eat("-");
        let t = self.bump();
        let val = match t.kind {
            K::Int => {
                t.s.parse::<i64>()
                    .ok()
                    .map(|v| Literal::Integer(if negative { -v } else { v }))
            }
            K::Real => {
                t.s.parse::<f64>()
                    .ok()
                    .map(|v| Literal::Float(if negative { -v } else { v }))
            }
            K::Str => Some(Literal::String(t.s.trim_matches('"').into())),
            K::Char => {
                t.s.trim_matches('\'')
                    .chars()
                    .next()
                    .map(Literal::Character)
            }
            K::Id if t.s == "true" || t.s == "false" => Some(Literal::Boolean(t.s == "true")),
            _ => None,
        };
        if self.cur().kind != K::Newline && self.cur().kind != K::Eof {
            self.diagnostics.push(
                Diagnostic::parser("Unexpected tokens after constant literal", self.cur().span)
                    .with_code("ALGOXH-P004"),
            );
            self.recover();
            return;
        }
        if let Some(value) = val {
            let end = self.t[self.i.saturating_sub(1)].span.end;
            let compatible = literal_matches_type(&ty, &value);
            if !compatible {
                self.diagnostics.push(
                    Diagnostic::semantic(
                        format!("Initializer does not match constant type for '{}'", n.s),
                        Span::new(name_start, end),
                    )
                    .with_code("ALGOXH-V008"),
                );
            } else {
                self.header
                    .declarations
                    .push(Declaration::Constant(Constant {
                        name: n.s,
                        span: Span::new(name_start, end),
                        documentation,
                        ty,
                        value,
                    }))
            }
        } else {
            self.diagnostics.push(
                Diagnostic::parser("Expected literal constant initializer", t.span)
                    .with_code("ALGOXH-P004"),
            )
        }
    }
    fn params(&mut self) -> Option<Vec<Parameter>> {
        if !self.eat("(") {
            self.err("Expected '(' after declaration name");
            return None;
        }
        let mut v = vec![];
        self.skip();
        while self.cur().kind != K::Eof {
            if self.cur().s == ")" {
                self.bump();
                return Some(v);
            }
            if self.cur().kind == K::Newline {
                let mut j = self.i + 1;
                while self.t[j].kind == K::Newline {
                    j += 1
                }
                if matches!(
                    self.t[j].s.to_ascii_lowercase().as_str(),
                    "function" | "procedure" | "type" | "const" | "library"
                ) {
                    self.err("Missing ')' before next declaration");
                    return None;
                }
                self.bump();
                continue;
            }
            let n = self.name()?;
            if v.iter().any(|p: &Parameter| p.name == n.s) {
                self.diagnostics.push(
                    Diagnostic::semantic(format!("Duplicate parameter '{}'", n.s), n.span)
                        .with_code("ALGOXH-V007"),
                );
            }
            if !self.eat(":") {
                self.err("Expected parameter type after ':'");
                return None;
            }
            let ty = self.ty()?;
            v.push(Parameter {
                name: n.s,
                span: n.span,
                ty,
            });
            if self.cur().kind == K::Newline {
                let mut j = self.i;
                while self.t[j].kind == K::Newline {
                    j += 1
                }
                if matches!(
                    self.t[j].s.to_ascii_lowercase().as_str(),
                    "function" | "procedure" | "type" | "const" | "library"
                ) {
                    self.err("Missing ')' before next declaration");
                    return None;
                }
            }
            self.skip();
            if self.eat(",") {
                self.skip()
            } else if self.cur().s != ")" {
                self.err("Expected ',' or ')' in parameter list");
                return None;
            }
        }
        Some(v)
    }
    fn function(&mut self, documentation: Option<String>, _start: usize) {
        let Some(n) = self.name() else { return };
        let name_start = n.span.start;
        let Some(parameters) = self.params() else {
            return;
        };
        self.skip();
        if !self.eat(":") {
            self.diagnostics.push(
                Diagnostic::parser("Function requires a return type", n.span)
                    .with_code("ALGOXH-V004"),
            );
            return;
        }
        if let Some(return_type) = self.ty() {
            let end = self.t[self.i.saturating_sub(1)].span.end;
            if self.cur().kind != K::Newline && self.cur().kind != K::Eof {
                self.err("Unexpected tokens after function signature");
                self.recover();
                return;
            }
            self.header
                .declarations
                .push(Declaration::Function(Function {
                    name: n.s,
                    span: Span::new(name_start, end),
                    documentation,
                    parameters,
                    return_type,
                }))
        }
    }
    fn procedure(&mut self, documentation: Option<String>, _start: usize) {
        let Some(n) = self.name() else { return };
        let name_start = n.span.start;
        if let Some(parameters) = self.params() {
            if self.eat(":") {
                let span = self.cur().span;
                self.diagnostics.push(
                    Diagnostic::parser("Procedures cannot declare a return type", span)
                        .with_code("ALGOXH-V009"),
                );
                self.recover();
                return;
            }
            self.header
                .declarations
                .push(Declaration::Procedure(Procedure {
                    name: n.s,
                    span: Span::new(name_start, self.t[self.i.saturating_sub(1)].span.end),
                    documentation,
                    parameters,
                }))
        }
    }
    fn recover(&mut self) {
        while self.cur().kind != K::Newline && self.cur().kind != K::Eof {
            self.bump();
        }
    }
    fn recover_line(&mut self) {
        self.recover();
        self.skip()
    }
}
fn literal_matches_type(ty: &Type, value: &Literal) -> bool {
    matches!(
        (ty, value),
        (Type::String, Literal::String(_))
            | (Type::Int, Literal::Integer(_))
            | (Type::Float, Literal::Float(_))
            | (Type::Double, Literal::Float(_))
            | (Type::Boolean, Literal::Boolean(_))
            | (Type::Character, Literal::Character(_))
    )
}
fn docs_text(lines: Vec<String>) -> Option<String> {
    (!lines.is_empty()).then(|| lines.join("\n"))
}
fn validate(h: &Header, ds: &mut Vec<Diagnostic>) {
    if h.library.is_none() {
        ds.push(
            Diagnostic::semantic("Missing library declaration", Span::new(0, 0))
                .with_code("ALGOXH-V001"),
        )
    } else if !pascal(&h.library.as_ref().unwrap().value) {
        ds.push(
            Diagnostic::semantic(
                "Library name must be PascalCase",
                h.library.as_ref().unwrap().span,
            )
            .with_code("ALGOXH-V002"),
        )
    }
    let mut names = HashMap::<String, Span>::new();
    let mut types = HashMap::<String, Span>::new();
    for d in &h.declarations {
        let (n, sp) = match d {
            Declaration::Type(x) => (x.name.as_str(), x.span),
            Declaration::Constant(x) => (x.name.as_str(), x.span),
            Declaration::Function(x) => (x.name.as_str(), x.span),
            Declaration::Procedure(x) => (x.name.as_str(), x.span),
        };
        if !pascal(n) {
            ds.push(
                Diagnostic::semantic(format!("Declaration name '{n}' must be PascalCase"), sp)
                    .with_code("ALGOXH-V002"),
            )
        }
        if names.insert(n.into(), sp).is_some() {
            ds.push(
                Diagnostic::semantic(format!("Duplicate declaration '{n}'"), sp)
                    .with_code("ALGOXH-V003"),
            )
        }
        if let Declaration::Type(t) = d {
            types.insert(t.name.clone(), sp);
        }
    }
    for d in &h.declarations {
        let ts: Vec<&Type> = match d {
            Declaration::Constant(x) => vec![&x.ty],
            Declaration::Function(x) => vec![&x.return_type],
            _ => vec![],
        };
        let ps: Vec<&Parameter> = match d {
            Declaration::Function(x) => x.parameters.iter().collect(),
            Declaration::Procedure(x) => x.parameters.iter().collect(),
            _ => vec![],
        };
        for t in ts.into_iter().chain(ps.into_iter().map(|p| &p.ty)) {
            if let Type::Custom(n) = t {
                if !types.contains_key(n) {
                    ds.push(
                        Diagnostic::semantic(
                            format!("Unknown custom type '{n}'"),
                            declaration_span(d),
                        )
                        .with_code("ALGOXH-V005"),
                    )
                }
            }
        }
        if let Declaration::Constant(c) = d {
            let compatible = literal_matches_type(&c.ty, &c.value);
            if !compatible {
                ds.push(
                    Diagnostic::semantic(
                        format!("Initializer does not match constant type for '{}'", c.name),
                        c.span,
                    )
                    .with_code("ALGOXH-V008"),
                );
            }
        }
    }
}
fn declaration_span(d: &Declaration) -> Span {
    match d {
        Declaration::Type(x) => x.span,
        Declaration::Constant(x) => x.span,
        Declaration::Function(x) => x.span,
        Declaration::Procedure(x) => x.span,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_a2d_and_keeps_float_distinct() {
        let s = "library A2D\ntype Window\nconst Enabled: boolean = true\nfunction Create(): Window\nfunction Measure(x: float): double\nprocedure Close(window: Window)\n";
        let o = parse(s);
        assert!(o.diagnostics.is_empty(), "{:?}", o.diagnostics);
        assert!(matches!(
            o.header.declarations[3],
            Declaration::Function(Function {
                return_type: Type::Double,
                ..
            })
        ));
        assert!(
            matches!(o.header.declarations[3],Declaration::Function(Function{parameters: ref p,..}) if p[0].ty==Type::Float)
        );
    }
    #[test]
    fn catches_missing_library_unknown_type_and_duplicate_name() {
        let o = parse("type Window\nfunction Build(x: Missing): Window\nprocedure Build()\n");
        assert!(o.diagnostics.iter().any(|d| d.code == Some("ALGOXH-V001")));
        assert!(o.diagnostics.iter().any(|d| d.code == Some("ALGOXH-V005")));
        assert!(o.diagnostics.iter().any(|d| d.code == Some("ALGOXH-V003")));
    }
    #[test]
    fn constants_require_matching_literals() {
        let o = parse(
            "library Test\nconst A: string = \"x\"\nconst B: int = 1\nconst C: float = 1.0\nconst D: double = 2.0\nconst E: boolean = true\nconst F: character = 'x'\nconst Bad: int = 1.0\n",
        );
        assert_eq!(
            o.diagnostics
                .iter()
                .filter(|d| d.code == Some("ALGOXH-V008"))
                .count(),
            1
        );
        assert!(matches!(&o.header.declarations[2],Declaration::Constant(c) if c.ty==Type::Float));
        assert!(matches!(&o.header.declarations[3],Declaration::Constant(c) if c.ty==Type::Double));
    }
    #[test]
    fn retains_valid_declaration_after_malformed_parameter_list() {
        let o = parse("library Test\nfunction Broken(x:)\nprocedure Good()\n");
        assert!(!o.diagnostics.is_empty());
        assert!(
            o.header
                .declarations
                .iter()
                .any(|d| matches!(d,Declaration::Procedure(p) if p.name=="Good"))
        );
    }
    #[test]
    fn multiline_and_documentation_attach_correctly() {
        let o = parse(
            "library Test\n/// type docs\n\n// ordinary\ntype Thing\n/// function docs\nfunction Build(\n x: int,\n y: double\n): Thing\n/// procedure docs\nprocedure Use(item: Thing)\n/// trailing",
        );
        assert!(o.diagnostics.is_empty(), "{:?}", o.diagnostics);
        assert!(
            matches!(&o.header.declarations[0],Declaration::Type(t) if t.documentation.as_deref()==Some("type docs"))
        );
        assert!(
            matches!(&o.header.declarations[1],Declaration::Function(f) if f.documentation.as_deref()==Some("function docs")&&f.parameters.len()==2&&f.return_type==Type::Custom("Thing".into()))
        );
        assert!(
            matches!(&o.header.declarations[2],Declaration::Procedure(p) if p.documentation.as_deref()==Some("procedure docs"))
        );
    }
    #[test]
    fn full_a2d_header_ast_acceptance() {
        let source = include_str!("../tests/fixtures/a2d.algoxh");
        let o = parse(source);
        assert!(o.diagnostics.is_empty(), "{:?}", o.diagnostics);
        assert_eq!(o.header.library.as_ref().unwrap().value, "A2D");
        let expected_types = [
            "Window",
            "Texture",
            "Vector2",
            "Color",
            "Rectangle",
            "AudioStream",
        ];
        let actual_types: Vec<_> = o
            .header
            .declarations
            .iter()
            .filter_map(|d| {
                if let Declaration::Type(t) = d {
                    Some(t.name.as_str())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(actual_types, expected_types);
        assert_eq!(
            o.header
                .declarations
                .iter()
                .filter(|d| matches!(d, Declaration::Type(_)))
                .count(),
            6
        );
        assert_eq!(
            o.header
                .declarations
                .iter()
                .filter(|d| matches!(d, Declaration::Constant(_)))
                .count(),
            3
        );
        assert_eq!(
            o.header
                .declarations
                .iter()
                .filter(|d| matches!(d, Declaration::Function(_)))
                .count(),
            6
        );
        assert_eq!(
            o.header
                .declarations
                .iter()
                .filter(|d| matches!(d, Declaration::Procedure(_)))
                .count(),
            6
        );
        let expected_functions: &[(&str, &[(&str, Type)], Type, &str)] = &[
            (
                "CreateWindow",
                &[
                    ("title", Type::String),
                    ("width", Type::Int),
                    ("height", Type::Int),
                ],
                Type::Custom("Window".into()),
                "Creates a new application window.",
            ),
            (
                "IsWindowOpen",
                &[("window", Type::Custom("Window".into()))],
                Type::Boolean,
                "Returns whether the window is still open.",
            ),
            (
                "CreateVector",
                &[("x", Type::Float), ("y", Type::Float)],
                Type::Custom("Vector2".into()),
                "Creates a two-dimensional vector.",
            ),
            (
                "VectorLength",
                &[("vector", Type::Custom("Vector2".into()))],
                Type::Double,
                "Returns the length of a vector.",
            ),
            (
                "LoadTexture",
                &[("path", Type::String)],
                Type::Custom("Texture".into()),
                "Loads a texture from an image file.",
            ),
            (
                "LoadAudio",
                &[("path", Type::String)],
                Type::Custom("AudioStream".into()),
                "Loads an audio file.",
            ),
        ];
        for (name, params, result, docs) in expected_functions {
            let f = o
                .header
                .declarations
                .iter()
                .find_map(|d| {
                    if let Declaration::Function(f) = d {
                        (f.name == *name).then_some(f)
                    } else {
                        None
                    }
                })
                .unwrap();
            assert_eq!(f.return_type, *result);
            assert_eq!(f.documentation.as_deref(), Some(*docs));
            assert_eq!(
                f.parameters
                    .iter()
                    .map(|p| (p.name.as_str(), p.ty.clone()))
                    .collect::<Vec<_>>(),
                *params
            );
        }
        let expected_procedures: &[(&str, &[(&str, Type)], &str)] = &[
            (
                "CloseWindow",
                &[("window", Type::Custom("Window".into()))],
                "Closes an existing window.",
            ),
            (
                "ClearBackground",
                &[("color", Type::Custom("Color".into()))],
                "Clears the screen with the specified color.",
            ),
            (
                "DrawRectangle",
                &[
                    ("x", Type::Int),
                    ("y", Type::Int),
                    ("width", Type::Int),
                    ("height", Type::Int),
                    ("color", Type::Custom("Color".into())),
                ],
                "Draws a rectangle.",
            ),
            (
                "UnloadTexture",
                &[("texture", Type::Custom("Texture".into()))],
                "Releases a texture resource.",
            ),
            (
                "PlayAudio",
                &[("audio", Type::Custom("AudioStream".into()))],
                "Starts audio playback.",
            ),
            (
                "StopAudio",
                &[("audio", Type::Custom("AudioStream".into()))],
                "Stops audio playback.",
            ),
        ];
        for (name, params, docs) in expected_procedures {
            let p = o
                .header
                .declarations
                .iter()
                .find_map(|d| {
                    if let Declaration::Procedure(p) = d {
                        (p.name == *name).then_some(p)
                    } else {
                        None
                    }
                })
                .unwrap();
            assert_eq!(p.documentation.as_deref(), Some(*docs));
            assert_eq!(
                p.parameters
                    .iter()
                    .map(|p| (p.name.as_str(), p.ty.clone()))
                    .collect::<Vec<_>>(),
                *params
            );
        }
        for d in &o.header.declarations {
            let sp = declaration_span(d);
            assert!(sp.start < sp.end && sp.end <= source.len());
            let text = &source[sp.start..sp.end];
            let name = match d {
                Declaration::Type(x) => &x.name,
                Declaration::Constant(x) => &x.name,
                Declaration::Function(x) => &x.name,
                Declaration::Procedure(x) => &x.name,
            };
            assert!(text.contains(name), "{text:?} does not contain {name}");
        }
    }
    #[test]
    fn docs_attach_by_category_and_do_not_leak_after_malformed() {
        let o = parse(
            "library Test\n/// type\ntype Thing\n/// const\nconst Count: int = 1\n/// function\nfunction Make(): Thing\n/// broken\nfunction Broken(x:)\n/// procedure\nprocedure Use(item: Thing)\n/// trailing",
        );
        assert_eq!(o.header.declarations.len(), 4);
        assert!(
            matches!(&o.header.declarations[0],Declaration::Type(t) if t.documentation.as_deref()==Some("type"))
        );
        assert!(
            matches!(&o.header.declarations[1],Declaration::Constant(c) if c.documentation.as_deref()==Some("const"))
        );
        assert!(
            matches!(&o.header.declarations[2],Declaration::Function(f) if f.documentation.as_deref()==Some("function"))
        );
        assert!(
            matches!(&o.header.declarations[3],Declaration::Procedure(p) if p.name=="Use"&&p.documentation.as_deref()==Some("procedure"))
        );
    }
    #[test]
    fn recovery_keeps_later_procedure_and_reports_return_syntax() {
        let o = parse("library Test\nprocedure Bad(): int\nprocedure Good(item: int)\n");
        assert!(o.diagnostics.iter().any(|d| d.code == Some("ALGOXH-V009")));
        assert!(
            matches!(o.header.declarations.last(),Some(Declaration::Procedure(p)) if p.name=="Good"&&p.parameters[0].ty==Type::Int)
        );
    }
    #[test]
    fn negative_constants_and_unsupported_expressions_are_checked() {
        let o = parse(
            "library Test\nconst Negative: int = -2\nconst Real: double = -1.5\nconst Bad: int = 1 + 2\n",
        );
        assert!(
            matches!(&o.header.declarations[0],Declaration::Constant(c) if c.value==Literal::Integer(-2))
        );
        assert!(
            matches!(&o.header.declarations[1],Declaration::Constant(c) if c.value==Literal::Float(-1.5))
        );
        assert!(o.diagnostics.iter().any(|d| d.code == Some("ALGOXH-P004")));
    }
    #[test]
    fn primitive_literal_compatibility_matrix_is_exact() {
        let rows = [
            ("string", ["\"s\"", "1", "1.0", "true", "'c'"]),
            ("int", ["\"s\"", "1", "1.0", "true", "'c'"]),
            ("float", ["\"s\"", "1", "1.0", "true", "'c'"]),
            ("double", ["\"s\"", "1", "1.0", "true", "'c'"]),
            ("boolean", ["\"s\"", "1", "1.0", "true", "'c'"]),
            ("character", ["\"s\"", "1", "1.0", "true", "'c'"]),
        ];
        for (ty, literals) in rows {
            for (i, literal) in literals.into_iter().enumerate() {
                let ok = matches!(
                    (ty, i),
                    ("string", 0)
                        | ("int", 1)
                        | ("float", 2)
                        | ("double", 2)
                        | ("boolean", 3)
                        | ("character", 4)
                );
                let o = parse(&format!("library Test\nconst Value: {ty} = {literal}\n"));
                let accepted = o
                    .header
                    .declarations
                    .iter()
                    .any(|d| matches!(d,Declaration::Constant(c) if c.name=="Value"));
                assert_eq!(accepted, ok, "{ty} = {literal}");
                assert_eq!(
                    o.diagnostics.iter().any(|d| d.code == Some("ALGOXH-V008")),
                    !ok,
                    "{ty} = {literal}: {:?}",
                    o.diagnostics
                );
            }
        }
    }
    #[test]
    fn recovery_cases_preserve_following_valid_declaration() {
        let cases = [
            ("function Broken(x: int\nfunction Good(): int\n", "Good"),
            ("function Broken(x:)\nfunction Good(): int\n", "Good"),
            (
                "function Broken(x: int): Missing\nfunction Good(): int\n",
                "Good",
            ),
            ("const Broken: int = nope\nconst Good: int = 4\n", "Good"),
            ("what IsThis\nfunction Good(): int\n", "Good"),
            ("type\nfunction Good(): int\n", "Good"),
            ("procedure Broken(): int\nprocedure Good(x: int)\n", "Good"),
        ];
        for (body, name) in cases {
            let o = parse(&format!("library Test\n{body}"));
            assert!(!o.diagnostics.is_empty(), "{body}");
            assert!(
                o.header.declarations.iter().any(|d| match d {
                    Declaration::Function(f) => f.name == name,
                    Declaration::Procedure(p) => p.name == name,
                    Declaration::Constant(c) => c.name == name,
                    _ => false,
                }),
                "{body}: {:?}",
                o.header.declarations
            );
        }
    }
    #[test]
    fn fixture_spans_match_exact_declaration_offsets_and_order() {
        let source = include_str!("../tests/fixtures/a2d.algoxh");
        let o = parse(source);
        let mut last = 0;
        for d in &o.header.declarations {
            let sp = declaration_span(d);
            let name = match d {
                Declaration::Type(x) => &x.name,
                Declaration::Constant(x) => &x.name,
                Declaration::Function(x) => &x.name,
                Declaration::Procedure(x) => &x.name,
            };
            let keyword = match d {
                Declaration::Type(_) => "type",
                Declaration::Constant(_) => "const",
                Declaration::Function(_) => "function",
                Declaration::Procedure(_) => "procedure",
            };
            let expected = source
                .lines()
                .scan(0usize, |offset, line| {
                    let current = *offset;
                    *offset += line.len() + 1;
                    Some((current, line))
                })
                .find_map(|(offset, line)| {
                    let trimmed = line.trim_start();
                    let indent = line.len() - trimmed.len();
                    trimmed
                        .strip_prefix(keyword)
                        .and_then(|rest| rest.strip_prefix(' '))
                        .filter(|rest| rest.starts_with(name))
                        .map(|_| offset + indent + keyword.len() + 1)
                })
                .unwrap();
            assert_eq!(sp.start, expected, "declaration span begins at name {name}");
            assert!(sp.end <= source.len() && sp.start < sp.end);
            assert!(sp.start >= last);
            last = sp.start;
        }
    }
}
