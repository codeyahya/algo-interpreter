use crate::ast::{ArrayTypeDeclaration, AssignmentTarget};
use crate::ast::{
    BinaryOperator, Expression, Program, Statement, UnaryOperator, VariableDeclaration,
};
use crate::ast::{ConstantDeclaration, ImportDeclaration, SelectionCase, VariableName};
use crate::ast::{FunctionDeclaration, Parameter, ProcedureDeclaration};
use crate::ast::{StructDeclaration, StructFieldDeclaration};
use crate::diagnostics::Diagnostic;
use crate::lexer::{LexOutput, Token, TokenKind};
use crate::types::{ArrayElementType, SimpleType};
use crate::types::{ArrayType, DeclaredType};
use std::collections::HashMap;

fn empty_program() -> Program {
    Program {
        name: String::new(),
        imports: Vec::new(),
        constants: Vec::new(),
        type_declarations: Vec::new(),
        struct_declarations: Vec::new(),
        variables: Vec::new(),
        procedures: Vec::new(),
        functions: Vec::new(),
        statements: Vec::new(),
    }
}

pub struct Parser {
    tokens: Vec<Token>,
    index: usize,
    parenthesis_depth: usize,
    named_array_types: HashMap<String, ArrayType>,
    named_struct_types: HashMap<String, Vec<StructFieldDeclaration>>,
    recovering: bool,
    diagnostics: Vec<Diagnostic>,
}

/// A partial syntax tree and the diagnostics produced while recovering.
///
/// Successfully parsed nodes are retained; malformed nodes are omitted. The program is
/// accessible for semantic inspection, but can only be extracted for execution when there
/// are no parse diagnostics.
#[derive(Debug, Clone, PartialEq)]
pub struct RecoverableParse {
    program: Program,
    pub diagnostics: Vec<Diagnostic>,
}

impl RecoverableParse {
    pub fn program(&self) -> &Program {
        &self.program
    }

    pub fn into_program(self) -> Result<Program, Vec<Diagnostic>> {
        if self.diagnostics.is_empty() {
            Ok(self.program)
        } else {
            Err(self.diagnostics)
        }
    }
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            index: 0,
            parenthesis_depth: 0,
            named_array_types: HashMap::new(),
            named_struct_types: HashMap::new(),
            recovering: false,
            diagnostics: Vec::new(),
        }
    }

    pub fn with_known_types(mut self, programs: &[Program]) -> Self {
        for program in programs {
            for declaration in &program.type_declarations {
                self.named_array_types.insert(
                    declaration.name.to_ascii_lowercase(),
                    declaration.array_type.clone(),
                );
            }
            for declaration in &program.struct_declarations {
                self.named_struct_types.insert(
                    declaration.name.to_ascii_lowercase(),
                    declaration.fields.clone(),
                );
            }
        }
        self
    }

    fn current(&self) -> &Token {
        self.tokens
            .get(self.index)
            .unwrap_or(&self.tokens[self.tokens.len() - 1])
    }
    fn previous(&self) -> &Token {
        &self.tokens[self.index.saturating_sub(1)]
    }
    fn advance(&mut self) -> &Token {
        if self.index < self.tokens.len() {
            self.index += 1;
        }
        let token_index = self.index - 1;
        match self.tokens[token_index].kind {
            TokenKind::LeftParen => self.parenthesis_depth += 1,
            TokenKind::RightParen => {
                self.parenthesis_depth = self.parenthesis_depth.saturating_sub(1)
            }
            _ => {}
        }
        &self.tokens[token_index]
    }
    fn keyword(&self, text: &str) -> bool {
        matches!(
            self.current().kind,
            TokenKind::Keyword | TokenKind::Identifier
        ) && self.current().text.eq_ignore_ascii_case(text)
    }
    fn identifier(&self) -> bool {
        self.current().kind == TokenKind::Identifier
    }
    fn check(&self, kind: TokenKind) -> bool {
        self.current().kind == kind
    }
    fn consume(&mut self, kind: TokenKind, message: &str) -> Result<&Token, Diagnostic> {
        if self.check(kind) {
            Ok(self.advance())
        } else {
            Err(Diagnostic::parser(message, self.current().span))
        }
    }
    fn skip_newlines(&mut self) {
        while self.check(TokenKind::Newline) || self.check(TokenKind::Semicolon) {
            self.advance();
        }
    }

    fn recover_statement(&mut self, diagnostic: Diagnostic, start: usize) {
        self.diagnostics.push(diagnostic);
        let mut expected_blocks = Vec::<&'static str>::new();
        let mut index = start;
        let error_index = self.index;
        while index < error_index && index < self.tokens.len() {
            let token = &self.tokens[index];
            if expected_blocks.is_empty()
                && (token.kind == TokenKind::Newline || token.kind == TokenKind::Semicolon)
            {
                self.index = index + 1;
                return;
            }
            self.update_recovery_blocks(index, &mut expected_blocks);
            index += 1;
        }

        while index < self.tokens.len() {
            let token = &self.tokens[index];
            if token.kind == TokenKind::EndOfFile {
                self.index = index;
                return;
            }
            if expected_blocks
                .last()
                .is_some_and(|end| is_expected_recovery_end(end, &token.text))
            {
                expected_blocks.pop();
                index += 1;
                self.index = index;
                if expected_blocks.is_empty() {
                    return;
                }
                continue;
            }
            if !expected_blocks.is_empty() && is_block_terminator(&token.text) {
                self.index = index;
                return;
            }
            if expected_blocks.is_empty() {
                if token.kind == TokenKind::Newline || token.kind == TokenKind::Semicolon {
                    self.index = index + 1;
                    return;
                }
                if is_block_terminator(&token.text)
                    || token.text.eq_ignore_ascii_case("Procedure")
                    || token.text.eq_ignore_ascii_case("Fonction")
                {
                    self.index = index;
                    return;
                }
            }
            self.update_recovery_blocks(index, &mut expected_blocks);
            index += 1;
        }
        self.index = self.tokens.len().saturating_sub(1);
    }

    fn parse_statement_recovering(&mut self) -> Result<Option<Statement>, Diagnostic> {
        let start = self.index;
        match self.parse_statement() {
            Ok(statement) => Ok(Some(statement)),
            Err(diagnostic) if self.recovering => {
                self.recover_statement(diagnostic, start);
                if self.index == start && !self.check(TokenKind::EndOfFile) {
                    self.advance();
                }
                Ok(None)
            }
            Err(diagnostic) => Err(diagnostic),
        }
    }

    fn update_recovery_blocks(&self, index: usize, expected: &mut Vec<&'static str>) {
        let Some(token) = self.tokens.get(index) else {
            return;
        };
        let ending = if token.text.eq_ignore_ascii_case("Si") {
            Some("FinSi")
        } else if token.text.eq_ignore_ascii_case("Pour") {
            Some("FinPour")
        } else if token.text.eq_ignore_ascii_case("TantQue") {
            Some("FinTantQue")
        } else if token.text.eq_ignore_ascii_case("Repeter") {
            Some("Jusqua")
        } else if token.text.eq_ignore_ascii_case("Selon") {
            Some("FinSelon")
        } else if token.text.eq_ignore_ascii_case("Essayer") {
            Some("FinEssayer")
        } else {
            None
        };
        if let Some(ending) = ending {
            expected.push(ending);
        } else if expected
            .last()
            .is_some_and(|end| is_expected_recovery_end(end, &token.text))
        {
            expected.pop();
        }
    }

    fn recover_line(&mut self) {
        while !self.check(TokenKind::Newline)
            && !self.check(TokenKind::Semicolon)
            && !self.check(TokenKind::EndOfFile)
            && !is_top_level_boundary(&self.current().text)
        {
            self.advance();
        }
        if self.check(TokenKind::Newline) || self.check(TokenKind::Semicolon) {
            self.advance();
        }
    }

    fn recover_line_after(&mut self, start: usize) {
        for index in start..self.index.min(self.tokens.len()) {
            if self.tokens[index].kind == TokenKind::Newline
                || self.tokens[index].kind == TokenKind::Semicolon
            {
                self.index = index + 1;
                return;
            }
        }
        self.recover_line();
    }

    fn recover_declaration(&mut self, diagnostic: Diagnostic, start: usize) {
        self.diagnostics.push(diagnostic);
        let is_struct = self
            .tokens
            .get(start + 2)
            .is_some_and(|token| token.text.eq_ignore_ascii_case("Struct"));
        if is_struct {
            while !self.check(TokenKind::EndOfFile) {
                if self.keyword("FinStruct") {
                    self.advance();
                    self.skip_newlines();
                    return;
                }
                if is_top_level_boundary(&self.current().text) {
                    return;
                }
                self.advance();
            }
        }
        self.recover_line_after(start);
        if self.index == start && !self.check(TokenKind::EndOfFile) {
            self.advance();
        }
    }

    fn recover_to_procedure_boundary(&mut self, start: usize) {
        let mut index = self.index.max(start + 1);
        while index < self.tokens.len() {
            let token = &self.tokens[index];
            if token.kind == TokenKind::EndOfFile
                || token.text.eq_ignore_ascii_case("Procedure")
                || token.text.eq_ignore_ascii_case("Fonction")
            {
                self.index = index;
                return;
            }
            if token.text.eq_ignore_ascii_case("Fin")
                || token.text.eq_ignore_ascii_case("FinProcedure")
                || token.text.eq_ignore_ascii_case("FinFonction")
            {
                self.index = index + 1;
                self.skip_newlines();
                return;
            }
            index += 1;
        }
        self.index = self.tokens.len().saturating_sub(1);
    }

    fn skip_expression_newlines(&mut self) {
        while self.parenthesis_depth > 0 && self.check(TokenKind::Newline) {
            self.advance();
        }
    }

    pub fn parse(mut self) -> Result<Program, Diagnostic> {
        self.parse_file(false)
    }

    pub fn parse_module(mut self) -> Result<Program, Diagnostic> {
        self.parse_file(true)
    }

    pub fn parse_recovering(mut self) -> RecoverableParse {
        self.recovering = true;
        self.parse_recovering_file(false)
    }

    pub fn parse_module_recovering(mut self) -> RecoverableParse {
        self.recovering = true;
        self.parse_recovering_file(true)
    }

    fn parse_recovering_file(mut self, allow_fragment: bool) -> RecoverableParse {
        let program = match self.parse_file(allow_fragment) {
            Ok(program) => program,
            Err(diagnostic) => {
                self.diagnostics.push(diagnostic);
                empty_program()
            }
        };
        RecoverableParse {
            program,
            diagnostics: self.diagnostics,
        }
    }

    /// Combine lexer and parser recovery without parsing a token stream that has lexical gaps.
    /// If lexing reported any diagnostic, only the lexical diagnostics are returned.
    pub fn parse_lexed_recovering(lexed: LexOutput, allow_fragment: bool) -> RecoverableParse {
        if !lexed.diagnostics.is_empty() {
            return RecoverableParse {
                program: empty_program(),
                diagnostics: lexed.diagnostics,
            };
        }
        let parser = Self::new(lexed.tokens);
        if allow_fragment {
            parser.parse_module_recovering()
        } else {
            parser.parse_recovering()
        }
    }

    fn parse_file(&mut self, allow_fragment: bool) -> Result<Program, Diagnostic> {
        self.skip_newlines();
        let mut imports = Vec::new();
        while self.keyword("Importer") {
            let start = self.index;
            let span = self.advance().span;
            if !self.check(TokenKind::String) {
                let d = Diagnostic::parser(
                    "Importer requires a quoted .algo or .algoxh path",
                    self.current().span,
                );
                if !self.recovering {
                    return Err(d);
                }
                self.diagnostics.push(d);
                self.recover_line_after(start);
                continue;
            }
            let path = self.advance().text.clone();
            imports.push(ImportDeclaration { path, span });
            self.skip_newlines();
        }
        let has_header = self.keyword("Algorithme");
        let name = if has_header {
            self.advance();
            if !self.identifier()
                && !["Importer", "Types", "Constantes", "Variables"]
                    .iter()
                    .any(|word| self.current().text.eq_ignore_ascii_case(word))
            {
                let diagnostic = Diagnostic::parser(
                    "Expected a program name after 'Algorithme'",
                    self.current().span,
                );
                if !self.recovering {
                    return Err(diagnostic);
                }
                self.diagnostics.push(diagnostic);
                if !self.check(TokenKind::Newline)
                    && !is_top_level_boundary(&self.current().text)
                    && !self.check(TokenKind::EndOfFile)
                {
                    self.advance();
                }
                "_incomplete".to_string()
            } else {
                self.advance().text.clone()
            }
        } else if allow_fragment {
            "_module".to_string()
        } else {
            String::new()
        };

        self.skip_newlines();
        while self.keyword("Importer") {
            let start = self.index;
            let span = self.advance().span;
            if !self.check(TokenKind::String) {
                let diagnostic = Diagnostic::parser(
                    "Importer requires a quoted .algo or .algoxh path",
                    self.current().span,
                );
                if !self.recovering {
                    return Err(diagnostic);
                }
                self.diagnostics.push(diagnostic);
                self.recover_line_after(start);
                continue;
            }
            let path = self.advance().text.clone();
            imports.push(ImportDeclaration { path, span });
            self.skip_newlines();
        }
        let mut constants = Vec::new();
        if self.keyword("Constantes") {
            self.advance();
            self.skip_newlines();
            while !self.keyword("Types")
                && !self.keyword("Variables")
                && !self.keyword("Debut")
                && !self.keyword("Procedure")
                && !self.keyword("Fonction")
                && !self.check(TokenKind::EndOfFile)
            {
                let start = self.index;
                match self.parse_constant_declaration() {
                    Ok(constant) => constants.push(constant),
                    Err(diagnostic) if self.recovering => {
                        self.diagnostics.push(diagnostic);
                        self.recover_line_after(start);
                        if self.index == start && !self.check(TokenKind::EndOfFile) {
                            self.advance();
                        }
                    }
                    Err(diagnostic) => return Err(diagnostic),
                }
                self.skip_newlines();
            }
        }
        let mut type_declarations = Vec::new();
        let mut struct_declarations = Vec::new();
        if self.keyword("Types") {
            self.advance();
            self.skip_newlines();
            while !self.keyword("Variables")
                && !self.keyword("Constantes")
                && !self.keyword("Procedure")
                && !self.keyword("Fonction")
                && !self.keyword("Debut")
                && !self.check(TokenKind::EndOfFile)
            {
                let start = self.index;
                let parsed = if self
                    .tokens
                    .get(self.index + 2)
                    .map(|t| t.text.eq_ignore_ascii_case("Struct"))
                    .unwrap_or(false)
                {
                    self.parse_struct_declaration()
                        .map(|value| (Some(value), None))
                } else if self
                    .tokens
                    .get(self.index + 1)
                    .map(|t| t.kind == TokenKind::Equal)
                    .unwrap_or(false)
                {
                    self.parse_array_type_declaration()
                        .map(|value| (None, Some(value)))
                } else {
                    self.parse_struct_declaration()
                        .map(|value| (Some(value), None))
                };
                match parsed {
                    Ok((structure, array_type)) => {
                        if let Some(structure) = structure {
                            struct_declarations.push(structure);
                        }
                        if let Some(array_type) = array_type {
                            type_declarations.push(array_type);
                        }
                    }
                    Err(diagnostic) if self.recovering => {
                        self.recover_declaration(diagnostic, start);
                    }
                    Err(diagnostic) => return Err(diagnostic),
                }
                self.skip_newlines();
            }
        }

        if constants.is_empty() && self.keyword("Constantes") {
            self.advance();
            self.skip_newlines();
            while !self.keyword("Variables")
                && !self.keyword("Procedure")
                && !self.keyword("Fonction")
                && !self.keyword("Debut")
                && !self.check(TokenKind::EndOfFile)
            {
                let start = self.index;
                match self.parse_constant_declaration() {
                    Ok(constant) => constants.push(constant),
                    Err(diagnostic) if self.recovering => {
                        self.diagnostics.push(diagnostic);
                        self.recover_line_after(start);
                        if self.index == start && !self.check(TokenKind::EndOfFile) {
                            self.advance();
                        }
                    }
                    Err(diagnostic) => return Err(diagnostic),
                }
                self.skip_newlines();
            }
        }

        let mut variables = Vec::new();
        if self.keyword("Variables") {
            self.advance();
            self.skip_newlines();
            while !self.keyword("Debut")
                && !self.keyword("Procedure")
                && !self.keyword("Fonction")
                && !self.check(TokenKind::EndOfFile)
            {
                if self.keyword("Procedure") || self.keyword("Fonction") {
                    break;
                }
                let start = self.index;
                match self.parse_variable() {
                    Ok(variable) => variables.push(variable),
                    Err(diagnostic) if self.recovering => {
                        self.diagnostics.push(diagnostic);
                        self.recover_line_after(start);
                        if self.index == start && !self.check(TokenKind::EndOfFile) {
                            self.advance();
                        }
                    }
                    Err(diagnostic) => return Err(diagnostic),
                }
                self.skip_newlines();
            }
        }

        let mut procedures = Vec::new();
        let mut functions = Vec::new();
        while self.keyword("Procedure") || self.keyword("Fonction") {
            let start = self.index;
            if self.keyword("Procedure") {
                match self.parse_procedure() {
                    Ok(procedure) => procedures.push(procedure),
                    Err(diagnostic) if self.recovering => {
                        self.diagnostics.push(diagnostic);
                        self.recover_to_procedure_boundary(start);
                    }
                    Err(diagnostic) => return Err(diagnostic),
                }
            } else {
                match self.parse_function() {
                    Ok(function) => functions.push(function),
                    Err(diagnostic) if self.recovering => {
                        self.diagnostics.push(diagnostic);
                        self.recover_to_procedure_boundary(start);
                    }
                    Err(diagnostic) => return Err(diagnostic),
                }
            }
            self.skip_newlines();
        }
        for (index, procedure) in procedures.iter().enumerate() {
            if procedures
                .iter()
                .skip(index + 1)
                .any(|other| other.name == procedure.name)
            {
                let diagnostic = Diagnostic::parser(
                    format!("Duplicate procedure declaration '{}'", procedure.name),
                    procedure.span,
                );
                if !self.recovering {
                    return Err(diagnostic);
                }
                self.diagnostics.push(diagnostic);
            }
            if functions
                .iter()
                .any(|function| function.name == procedure.name)
            {
                let diagnostic = Diagnostic::parser(
                    format!(
                        "Duplicate declaration '{}' for procedure/function identifier",
                        procedure.name
                    ),
                    procedure.span,
                );
                if !self.recovering {
                    return Err(diagnostic);
                }
                self.diagnostics.push(diagnostic);
            }
        }
        for (index, function) in functions.iter().enumerate() {
            if functions
                .iter()
                .skip(index + 1)
                .any(|other| other.name == function.name)
            {
                let diagnostic = Diagnostic::parser(
                    format!("Duplicate function declaration '{}'", function.name),
                    function.span,
                );
                if !self.recovering {
                    return Err(diagnostic);
                }
                self.diagnostics.push(diagnostic);
            }
        }

        let has_declarations = !imports.is_empty()
            || !constants.is_empty()
            || !type_declarations.is_empty()
            || !struct_declarations.is_empty()
            || !variables.is_empty()
            || !procedures.is_empty()
            || !functions.is_empty();
        if !self.keyword("Debut")
            && (allow_fragment || (!has_header && has_declarations))
            && self.check(TokenKind::EndOfFile)
        {
            return Ok(Program {
                name,
                imports,
                constants,
                type_declarations,
                struct_declarations,
                variables,
                procedures,
                functions,
                statements: Vec::new(),
            });
        }
        if !self.keyword("Debut") {
            let diagnostic = Diagnostic::parser("Expected 'Debut'", self.current().span);
            if !self.recovering {
                return Err(diagnostic);
            }
            self.diagnostics.push(diagnostic);
            while !self.keyword("Debut") && !self.check(TokenKind::EndOfFile) {
                self.advance();
            }
            if self.check(TokenKind::EndOfFile) {
                return Ok(Program {
                    name,
                    imports,
                    constants,
                    type_declarations,
                    struct_declarations,
                    variables,
                    procedures,
                    functions,
                    statements: Vec::new(),
                });
            }
        }
        self.advance();
        self.skip_newlines();

        let mut statements = Vec::new();
        while !self.keyword("Fin") && !self.check(TokenKind::EndOfFile) {
            if let Some(statement) = self.parse_statement_recovering()? {
                statements.push(statement);
            }
            self.skip_newlines();
        }
        if !self.keyword("Fin") {
            let diagnostic = Diagnostic::parser(
                "Expected 'Fin' at the end of the main block",
                self.current().span,
            );
            if !self.recovering {
                return Err(diagnostic);
            }
            self.diagnostics.push(diagnostic);
        } else {
            self.advance();
        }
        self.skip_newlines();
        if !self.check(TokenKind::EndOfFile) {
            let diagnostic =
                Diagnostic::parser("Unexpected content after 'Fin'", self.current().span);
            if !self.recovering {
                return Err(diagnostic);
            }
            self.diagnostics.push(diagnostic);
        }
        Ok(Program {
            name,
            imports,
            constants,
            type_declarations,
            struct_declarations,
            variables,
            procedures,
            functions,
            statements,
        })
    }

    fn parse_struct_declaration(&mut self) -> Result<StructDeclaration, Diagnostic> {
        let span = self.current().span;
        if !self.identifier() {
            return Err(Diagnostic::parser(
                "Expected a structure type name",
                self.current().span,
            ));
        }
        let name = self.advance().text.clone();
        self.consume(TokenKind::Equal, "Expected '=' after structure name")?;
        if !self.keyword("Struct") {
            return Err(Diagnostic::parser(
                "Expected 'Struct' in structure declaration",
                self.current().span,
            ));
        }
        self.advance();
        self.skip_newlines();
        let mut fields = Vec::new();
        while !self.keyword("FinStruct") && !self.check(TokenKind::EndOfFile) {
            let field_span = self.current().span;
            if !self.identifier() {
                return Err(Diagnostic::parser(
                    "Expected a structure field name",
                    self.current().span,
                ));
            }
            let field_name = self.advance().text.clone();
            self.consume(TokenKind::Colon, "Expected ':' after structure field name")?;
            if !matches!(
                self.current().kind,
                TokenKind::Identifier | TokenKind::Keyword
            ) {
                return Err(Diagnostic::parser(
                    "Expected a structure field type",
                    self.current().span,
                ));
            }
            let type_text = self.advance().text.clone();
            let type_name = if let Some(simple) = SimpleType::parse(&type_text) {
                DeclaredType::Simple(simple)
            } else if let Some(array) = self
                .named_array_types
                .get(&type_text.to_ascii_lowercase())
                .cloned()
            {
                DeclaredType::Array(array)
            } else if let Some(_) = self
                .named_struct_types
                .get(&type_text.to_ascii_lowercase())
                .cloned()
            {
                DeclaredType::Struct(type_text)
            } else {
                return Err(Diagnostic::parser(
                    format!("Unknown structure field type '{}'", type_text),
                    self.previous().span,
                ));
            };
            fields.push(StructFieldDeclaration {
                name: field_name,
                type_name,
                span: field_span,
            });
            self.skip_newlines();
        }
        if !self.keyword("FinStruct") {
            return Err(Diagnostic::parser(
                "Expected 'FinStruct' to terminate structure declaration",
                self.current().span,
            ));
        }
        self.advance();
        self.named_struct_types
            .insert(name.to_ascii_lowercase(), fields.clone());
        Ok(StructDeclaration { name, fields, span })
    }

    fn parse_constant_declaration(&mut self) -> Result<ConstantDeclaration, Diagnostic> {
        if !self.identifier() {
            return Err(Diagnostic::parser(
                "Expected a constant name",
                self.current().span,
            ));
        }
        let token = self.advance().clone();
        self.consume(TokenKind::Equal, "Expected '=' after constant name")?;
        let value = self.parse_expression()?;
        Ok(ConstantDeclaration {
            name: token.text,
            value,
            span: token.span,
        })
    }

    fn parse_variable(&mut self) -> Result<VariableDeclaration, Diagnostic> {
        if !self.identifier() {
            return Err(Diagnostic::parser(
                "Expected a variable name",
                self.current().span,
            ));
        }
        let token = self.advance().clone();
        let mut names = vec![VariableName {
            name: token.text,
            span: token.span,
        }];
        while self.check(TokenKind::Comma) {
            self.advance();
            while self.check(TokenKind::Newline) {
                self.advance();
            }
            if !self.identifier() {
                return Err(Diagnostic::parser(
                    "Expected a variable name after ','",
                    self.current().span,
                ));
            }
            let token = self.advance().clone();
            names.push(VariableName {
                name: token.text,
                span: token.span,
            });
        }
        self.consume(
            TokenKind::Colon,
            "Expected ':' after the variable name list",
        )?;
        if !matches!(
            self.current().kind,
            TokenKind::Identifier | TokenKind::Keyword
        ) {
            return Err(Diagnostic::parser(
                "Expected a variable type",
                self.current().span,
            ));
        }
        let type_text = self.advance().text.clone();
        let type_name = if let Some(simple) = SimpleType::parse(&type_text) {
            DeclaredType::Simple(simple)
        } else if type_text.eq_ignore_ascii_case("Fichier") {
            if self.keyword("Texte") {
                self.advance();
                DeclaredType::TextFile
            } else if self.keyword("Binaire") {
                self.advance();
                if !self.keyword("De") {
                    return Err(Diagnostic::parser(
                        "Expected 'de' after 'Fichier binaire'",
                        self.current().span,
                    ));
                }
                self.advance();
                if !self.identifier() {
                    return Err(Diagnostic::parser(
                        "Expected a structure type name for binary file",
                        self.current().span,
                    ));
                }
                let record_type = self.advance().text.clone();
                if !self
                    .named_struct_types
                    .contains_key(&record_type.to_ascii_lowercase())
                {
                    return Err(Diagnostic::parser(
                        format!("Unknown binary record structure '{}'", record_type),
                        self.previous().span,
                    ));
                }
                DeclaredType::BinaryFile(record_type)
            } else {
                return Err(Diagnostic::parser(
                    "Expected 'texte' or 'binaire' after 'Fichier'",
                    self.current().span,
                ));
            }
        } else if let Some(array_type) = self
            .named_array_types
            .get(&type_text.to_ascii_lowercase())
            .cloned()
        {
            DeclaredType::Array(array_type)
        } else if self
            .named_struct_types
            .contains_key(&type_text.to_ascii_lowercase())
        {
            DeclaredType::Struct(type_text)
        } else if type_text.eq_ignore_ascii_case("tableau") {
            self.parse_array_type_after_keyword()?
        } else if let Some(_) = self.named_struct_types.get(&type_text.to_ascii_lowercase()) {
            DeclaredType::Struct(type_text)
        } else {
            return Err(Diagnostic::parser(
                format!("Unknown variable type '{}'", type_text),
                self.previous().span,
            ));
        };
        Ok(VariableDeclaration { names, type_name })
    }

    fn parse_array_type_declaration(&mut self) -> Result<ArrayTypeDeclaration, Diagnostic> {
        let start = self.current().span;
        if !self.identifier() {
            return Err(Diagnostic::parser(
                "Expected an array type name",
                self.current().span,
            ));
        }
        let name = self.advance().text.clone();
        self.consume(
            TokenKind::Equal,
            "Expected '=' in an array type declaration",
        )?;
        if !self.keyword("Tableau") {
            return Err(Diagnostic::parser(
                "Expected 'tableau[...]' in an array type declaration",
                self.current().span,
            ));
        }
        self.advance();
        let DeclaredType::Array(array_type) = self.parse_array_type_after_keyword()? else {
            return Err(Diagnostic::parser(
                "Expected an array type",
                self.current().span,
            ));
        };
        self.named_array_types
            .insert(name.to_ascii_lowercase(), array_type.clone());
        Ok(ArrayTypeDeclaration {
            name,
            array_type,
            span: start,
        })
    }

    fn parse_array_type_after_keyword(&mut self) -> Result<DeclaredType, Diagnostic> {
        self.consume(TokenKind::LeftBracket, "Expected '[' after 'tableau'")?;
        let mut dimensions = Vec::new();
        loop {
            let lower = self.parse_bound_integer("lower array bound")?;
            if !self.check(TokenKind::Dot) {
                return Err(Diagnostic::parser(
                    "Expected '..' between array bounds",
                    self.current().span,
                ));
            }
            self.advance();
            if !self.check(TokenKind::Dot) {
                return Err(Diagnostic::parser(
                    "Expected '..' between array bounds",
                    self.current().span,
                ));
            }
            self.advance();
            let upper = self.parse_bound_integer("upper array bound")?;
            if lower > upper {
                return Err(Diagnostic::parser(
                    "Array lower bound must not exceed its upper bound",
                    self.current().span,
                ));
            }
            dimensions.push((lower, upper));
            if self.check(TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        let mut size = 1i64;
        for (lower, upper) in &dimensions {
            let length = upper
                .checked_sub(*lower)
                .and_then(|value| value.checked_add(1));
            let Some(length) = length else {
                return Err(Diagnostic::parser(
                    "Array dimension size is too large",
                    self.current().span,
                ));
            };
            size = size.checked_mul(length).ok_or_else(|| {
                Diagnostic::parser("Array size is too large", self.current().span)
            })?;
        }
        if usize::try_from(size).is_err() {
            return Err(Diagnostic::parser(
                "Array size is too large for this platform",
                self.current().span,
            ));
        }
        self.consume(TokenKind::RightBracket, "Expected ']' after array bounds")?;
        if !self.keyword("De") {
            return Err(Diagnostic::parser(
                "Expected 'de' after array bounds",
                self.current().span,
            ));
        }
        self.advance();
        if !matches!(
            self.current().kind,
            TokenKind::Identifier | TokenKind::Keyword
        ) {
            return Err(Diagnostic::parser(
                "Expected an array element type",
                self.current().span,
            ));
        }
        let element_text = self.advance().text.clone();
        let element_type = if let Some(simple) = SimpleType::parse(&element_text) {
            ArrayElementType::Simple(simple)
        } else if self
            .named_struct_types
            .contains_key(&element_text.to_ascii_lowercase())
        {
            ArrayElementType::Struct(element_text)
        } else {
            return Err(Diagnostic::parser(
                format!("Invalid array element type '{}'", element_text),
                self.previous().span,
            ));
        };
        Ok(DeclaredType::Array(ArrayType {
            dimensions,
            element_type,
        }))
    }

    fn parse_bound_integer(&mut self, description: &str) -> Result<i64, Diagnostic> {
        let negative = if self.check(TokenKind::Minus) {
            self.advance();
            true
        } else {
            false
        };
        if self.current().kind != TokenKind::Integer {
            return Err(Diagnostic::parser(
                format!("Expected an integer {}", description),
                self.current().span,
            ));
        }
        let text = self.advance().text.clone();
        let mut value = text.parse::<i64>().map_err(|_| {
            Diagnostic::parser(
                format!("Invalid integer {}", description),
                self.previous().span,
            )
        })?;
        if negative {
            value = value.checked_neg().ok_or_else(|| {
                Diagnostic::parser(
                    format!("Invalid integer {}", description),
                    self.previous().span,
                )
            })?;
        }
        Ok(value)
    }

    fn parse_parameters(&mut self) -> Result<Vec<Parameter>, Diagnostic> {
        self.consume(TokenKind::LeftParen, "Expected '(' before parameters")?;
        let mut parameters = Vec::new();
        if self.check(TokenKind::RightParen) {
            self.advance();
            return Ok(parameters);
        }
        loop {
            let by_reference = if self.keyword("Var") {
                self.advance();
                true
            } else {
                false
            };
            let mut names = Vec::new();
            loop {
                if !self.identifier() {
                    return Err(Diagnostic::parser(
                        "Expected a parameter name",
                        self.current().span,
                    ));
                }
                let name = self.advance();
                names.push((name.text.clone(), name.span));
                if !self.check(TokenKind::Comma) {
                    break;
                }
                self.advance();
                if !self.identifier() {
                    return Err(Diagnostic::parser(
                        "Expected a parameter name after ','",
                        self.current().span,
                    ));
                }
            }
            self.consume(TokenKind::Colon, "Expected ':' after parameter name")?;
            if !matches!(
                self.current().kind,
                TokenKind::Identifier | TokenKind::Keyword
            ) {
                return Err(Diagnostic::parser(
                    "Expected a parameter type",
                    self.current().span,
                ));
            }
            let type_text = self.advance().text.clone();
            let type_name = if let Some(simple) = SimpleType::parse(&type_text) {
                DeclaredType::Simple(simple)
            } else if let Some(array_type) = self
                .named_array_types
                .get(&type_text.to_ascii_lowercase())
                .cloned()
            {
                DeclaredType::Array(array_type)
            } else if self
                .named_struct_types
                .contains_key(&type_text.to_ascii_lowercase())
            {
                DeclaredType::Struct(type_text)
            } else if type_text.eq_ignore_ascii_case("tableau") {
                self.parse_array_type_after_keyword()?
            } else {
                return Err(Diagnostic::parser(
                    format!("Unknown parameter type '{}'", type_text),
                    self.previous().span,
                ));
            };
            parameters.extend(names.into_iter().map(|(name, span)| Parameter {
                name,
                type_name: type_name.clone(),
                by_reference,
                span,
            }));
            if self.check(TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.consume(TokenKind::RightParen, "Expected ')' after parameters")?;
        Ok(parameters)
    }

    fn parse_local_variables(&mut self) -> Result<Vec<VariableDeclaration>, Diagnostic> {
        let mut variables = Vec::new();
        if self.keyword("Variables") {
            self.advance();
            self.skip_newlines();
            while !self.keyword("Debut") && !self.check(TokenKind::EndOfFile) {
                variables.push(self.parse_variable()?);
                self.skip_newlines();
            }
        }
        Ok(variables)
    }

    fn parse_procedure(&mut self) -> Result<ProcedureDeclaration, Diagnostic> {
        let span = self.advance().span;
        if !self.identifier() {
            return Err(Diagnostic::parser(
                "Expected a procedure name",
                self.current().span,
            ));
        }
        let name = self.advance().text.clone();
        let parameters = self.parse_parameters()?;
        self.skip_newlines();
        let local_variables = self.parse_local_variables()?;
        if !self.keyword("Debut") {
            return Err(Diagnostic::parser(
                "Expected 'Debut' in procedure declaration",
                self.current().span,
            ));
        }
        self.advance();
        self.skip_newlines();
        let body = self.parse_declaration_block()?;
        Ok(ProcedureDeclaration {
            name,
            parameters,
            local_variables,
            body,
            span,
        })
    }

    fn parse_function(&mut self) -> Result<FunctionDeclaration, Diagnostic> {
        let span = self.advance().span;
        if !self.identifier() {
            return Err(Diagnostic::parser(
                "Expected a function name",
                self.current().span,
            ));
        }
        let name = self.advance().text.clone();
        let parameters = self.parse_parameters()?;
        self.consume(TokenKind::Colon, "Expected ':' before function return type")?;
        if !matches!(
            self.current().kind,
            TokenKind::Identifier | TokenKind::Keyword
        ) {
            return Err(Diagnostic::parser(
                "Expected a function return type",
                self.current().span,
            ));
        }
        let return_text = self.advance().text.clone();
        let return_type = if let Some(simple) = SimpleType::parse(&return_text) {
            DeclaredType::Simple(simple)
        } else if let Some(array_type) = self
            .named_array_types
            .get(&return_text.to_ascii_lowercase())
            .cloned()
        {
            DeclaredType::Array(array_type)
        } else if self
            .named_struct_types
            .contains_key(&return_text.to_ascii_lowercase())
        {
            DeclaredType::Struct(return_text)
        } else if return_text.eq_ignore_ascii_case("tableau") {
            self.parse_array_type_after_keyword()?
        } else {
            return Err(Diagnostic::parser(
                format!("Unknown function return type '{}'", return_text),
                self.previous().span,
            ));
        };
        self.skip_newlines();
        let local_variables = self.parse_local_variables()?;
        if !self.keyword("Debut") {
            return Err(Diagnostic::parser(
                "Expected 'Debut' in function declaration",
                self.current().span,
            ));
        }
        self.advance();
        self.skip_newlines();
        let body = self.parse_declaration_block()?;
        Ok(FunctionDeclaration {
            name,
            parameters,
            return_type,
            local_variables,
            body,
            span,
        })
    }

    fn parse_declaration_block(&mut self) -> Result<Vec<Statement>, Diagnostic> {
        let mut statements = Vec::new();
        loop {
            self.skip_newlines();
            if self.keyword("Fin") || self.keyword("FinProcedure") || self.keyword("FinFonction") {
                self.advance();
                return Ok(statements);
            }
            if self.check(TokenKind::EndOfFile) {
                return Err(Diagnostic::parser(
                    "Expected 'Fin' to terminate declaration",
                    self.current().span,
                ));
            }
            if self.recovering && is_block_terminator(&self.current().text) {
                return Err(Diagnostic::parser(
                    "Expected 'Fin' to terminate declaration",
                    self.current().span,
                ));
            }
            if let Some(statement) = self.parse_statement_recovering()? {
                statements.push(statement);
            }
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, Diagnostic> {
        if self.keyword("Essayer") {
            let span = self.advance().span;
            self.skip_newlines();
            let try_body =
                self.parse_block_until(&["Attraper", "Finalement", "FinEssayer"], "FinEssayer")?;
            let mut catch_body = None;
            let mut finally_body = None;
            if self.keyword("Attraper") {
                self.advance();
                self.skip_newlines();
                catch_body =
                    Some(self.parse_block_until(&["Finalement", "FinEssayer"], "FinEssayer")?);
            }
            if self.keyword("Finalement") {
                self.advance();
                self.skip_newlines();
                finally_body = Some(self.parse_block_until(&["FinEssayer"], "FinEssayer")?);
            }
            if !self.keyword("FinEssayer") {
                return Err(Diagnostic::parser(
                    "Expected 'FinEssayer' to terminate Essayer",
                    self.current().span,
                ));
            }
            self.advance();
            return Ok(Statement::TryCatch {
                try_body,
                catch_body,
                finally_body,
                span,
            });
        }
        if self.keyword("Selon") {
            let span = self.advance().span;
            let selector = self.parse_expression()?;
            if !self.keyword("Faire") {
                return Err(Diagnostic::parser(
                    "Expected 'Faire' after Selon selector",
                    self.current().span,
                ));
            }
            self.advance();
            let mut cases = Vec::new();
            let mut else_body = Vec::new();
            loop {
                self.skip_newlines();
                if self.keyword("Sinon") {
                    self.advance();
                    self.skip_newlines();
                    while !self.keyword("FinSelon") && !self.check(TokenKind::EndOfFile) {
                        if let Some(statement) = self.parse_statement_recovering()? {
                            else_body.push(statement);
                        }
                        self.skip_newlines();
                    }
                    break;
                }
                if self.keyword("FinSelon") {
                    break;
                }
                if self.check(TokenKind::EndOfFile) {
                    return Err(Diagnostic::parser(
                        "Expected 'FinSelon' to terminate Selon",
                        self.current().span,
                    ));
                }
                let case_span = self.current().span;
                let mut values = vec![self.parse_expression()?];
                while self.check(TokenKind::Comma) {
                    self.advance();
                    values.push(self.parse_expression()?);
                }
                self.consume(TokenKind::Colon, "Expected ':' after Selon case values")?;
                self.skip_newlines();
                let mut body = Vec::new();
                while !self.keyword("Sinon")
                    && !self.keyword("FinSelon")
                    && !self.check(TokenKind::EndOfFile)
                {
                    if self.is_selection_case_start() {
                        break;
                    }
                    if let Some(statement) = self.parse_statement_recovering()? {
                        body.push(statement);
                    }
                    self.skip_newlines();
                }
                cases.push(SelectionCase {
                    values,
                    body,
                    span: case_span,
                });
            }
            if !self.keyword("FinSelon") {
                return Err(Diagnostic::parser(
                    "Expected 'FinSelon' to terminate Selon",
                    self.current().span,
                ));
            }
            if cases.is_empty() {
                return Err(Diagnostic::parser("Selon requires at least one case", span));
            }
            self.advance();
            return Ok(Statement::Selection {
                selector,
                cases,
                else_body,
                span,
            });
        }
        if self.keyword("Ouvrir") {
            let span = self.advance().span;
            self.consume(TokenKind::LeftParen, "Expected '(' after 'Ouvrir'")?;
            if !self.identifier() {
                return Err(Diagnostic::parser(
                    "Ouvrir requires a file variable",
                    self.current().span,
                ));
            }
            let name = self.advance().text.clone();
            self.consume(TokenKind::Comma, "Expected ',' after file name")?;
            if !self.identifier() {
                return Err(Diagnostic::parser(
                    "Ouvrir mode must be W, L, or A",
                    self.current().span,
                ));
            }
            let mode_text = self.advance().text.clone();
            let mode = match mode_text.as_str() {
                "W" => 'W',
                "L" => 'L',
                "A" => 'A',
                _ => {
                    return Err(Diagnostic::parser(
                        "Ouvrir mode must be exactly W, L, or A",
                        self.previous().span,
                    ));
                }
            };
            self.consume(TokenKind::RightParen, "Expected ')' after Ouvrir arguments")?;
            return Ok(Statement::OpenFile { name, mode, span });
        }
        if self.keyword("Fermer") {
            let span = self.advance().span;
            self.consume(TokenKind::LeftParen, "Expected '(' after 'Fermer'")?;
            if !self.identifier() {
                return Err(Diagnostic::parser(
                    "Fermer requires a file variable",
                    self.current().span,
                ));
            }
            let name = self.advance().text.clone();
            self.consume(TokenKind::RightParen, "Expected ')' after Fermer variable")?;
            return Ok(Statement::CloseFile { name, span });
        }
        if self.keyword("Lire_ligne") {
            let span = self.advance().span;
            self.consume(TokenKind::LeftParen, "Expected '(' after 'lire_ligne'")?;
            if !self.identifier() {
                return Err(Diagnostic::parser(
                    "lire_ligne requires a file variable",
                    self.current().span,
                ));
            }
            let name = self.advance().text.clone();
            self.consume(TokenKind::Comma, "Expected ',' in lire_ligne")?;
            if !self.identifier() {
                return Err(Diagnostic::parser(
                    "lire_ligne requires a string destination",
                    self.current().span,
                ));
            }
            let destination = self.advance().text.clone();
            self.consume(
                TokenKind::RightParen,
                "Expected ')' after lire_ligne arguments",
            )?;
            return Ok(Statement::ReadFile {
                name,
                destination,
                line: true,
                span,
            });
        }
        if self.keyword("Ecrire") {
            let start = self.advance().span;
            self.consume(TokenKind::LeftParen, "Expected '(' after 'Ecrire'")?;
            self.skip_expression_newlines();
            let mut arguments = Vec::new();
            if !self.check(TokenKind::RightParen) {
                loop {
                    arguments.push(self.parse_expression()?);
                    self.skip_expression_newlines();
                    if self.check(TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
            }
            self.skip_expression_newlines();
            self.consume(TokenKind::RightParen, "Expected ')' after Ecrire arguments")?;
            return Ok(Statement::Write {
                arguments,
                span: start,
            });
        }
        if self.keyword("Lire") {
            let span = self.advance().span;
            self.consume(TokenKind::LeftParen, "Expected '(' after 'Lire'")?;
            if self.identifier() {
                let name = self.current().text.clone();
                let saved_index = self.index;
                self.advance();
                if self.check(TokenKind::Comma) {
                    self.advance();
                    if !self.identifier() {
                        return Err(Diagnostic::parser(
                            "lire requires a destination variable",
                            self.current().span,
                        ));
                    }
                    let destination = self.advance().text.clone();
                    self.consume(TokenKind::RightParen, "Expected ')' after lire arguments")?;
                    return Ok(Statement::ReadFile {
                        name,
                        destination,
                        line: false,
                        span,
                    });
                }
                self.index = saved_index;
            }
            let expression = self.parse_expression()?;
            let target = match expression {
                Expression::Variable { name, .. } => AssignmentTarget::Variable(name),
                Expression::ArrayAccess {
                    name,
                    indexes,
                    span,
                } => AssignmentTarget::ArrayElement {
                    name,
                    indexes,
                    span,
                },
                Expression::StructField { name, field, span } => {
                    AssignmentTarget::StructField { name, field, span }
                }
                Expression::ArrayElementField {
                    name,
                    indexes,
                    field,
                    span,
                } => AssignmentTarget::ArrayElementField {
                    name,
                    indexes,
                    field,
                    span,
                },
                other => {
                    return Err(Diagnostic::parser(
                        "Lire requires a mutable variable, array element, or structure field",
                        other.span(),
                    ));
                }
            };
            self.consume(TokenKind::RightParen, "Expected ')' after Lire variable")?;
            return Ok(Statement::Input { target, span });
        }
        if self.keyword("Si") {
            let span = self.advance().span;
            let condition = self.parse_expression()?;
            if !self.keyword("Alors") {
                return Err(Diagnostic::parser(
                    "Expected 'Alors' after the Si condition",
                    self.current().span,
                ));
            }
            self.advance();
            self.skip_newlines();
            let then_body = self.parse_block_until(&["Sinon", "FinSi"], "FinSi")?;
            let mut else_body = Vec::new();
            if self.keyword("Sinon") {
                self.advance();
                self.skip_newlines();
                else_body = self.parse_block_until(&["FinSi"], "FinSi")?;
            }
            if !self.keyword("FinSi") {
                return Err(Diagnostic::parser(
                    "Expected 'FinSi' to terminate the Si statement",
                    self.current().span,
                ));
            }
            self.advance();
            return Ok(Statement::IfStatement {
                condition,
                then_body,
                else_body,
                span,
            });
        }
        if self.keyword("Pour") {
            let span = self.advance().span;
            if !self.identifier() {
                return Err(Diagnostic::parser(
                    "Pour requires an integer loop variable",
                    self.current().span,
                ));
            }
            let variable = self.advance().text.clone();
            if !self.keyword("De") {
                return Err(Diagnostic::parser(
                    "Expected 'de' after the Pour loop variable",
                    self.current().span,
                ));
            }
            self.advance();
            let start = self.parse_expression()?;
            if !self.keyword("A") {
                return Err(Diagnostic::parser(
                    "Expected 'a' between the For-loop boundaries",
                    self.current().span,
                ));
            }
            self.advance();
            let end = self.parse_expression()?;
            let step = if self.check(TokenKind::LeftParen) {
                self.advance();
                if !self.keyword("pas") {
                    return Err(Diagnostic::parser(
                        "Expected 'pas' in Pour step clause",
                        self.current().span,
                    ));
                }
                self.advance();
                if !self.check(TokenKind::Equal) {
                    return Err(Diagnostic::parser(
                        "Expected '=' after 'pas'",
                        self.current().span,
                    ));
                }
                self.advance();
                let step = self.parse_expression()?;
                if !self.check(TokenKind::RightParen) {
                    return Err(Diagnostic::parser(
                        "Expected ')' after Pour step expression",
                        self.current().span,
                    ));
                }
                self.advance();
                Some(step)
            } else {
                None
            };
            if !self.keyword("Faire") {
                return Err(Diagnostic::parser(
                    "Expected 'faire' after the Pour loop boundary",
                    self.current().span,
                ));
            }
            self.advance();
            self.skip_newlines();
            let body = self.parse_block_until(&["FinPour"], "FinPour")?;
            if !self.keyword("FinPour") {
                return Err(Diagnostic::parser(
                    "Expected 'FinPour' to terminate the Pour statement",
                    self.current().span,
                ));
            }
            self.advance();
            return Ok(Statement::ForStatement {
                variable,
                start,
                end,
                step,
                body,
                span,
            });
        }
        if self.keyword("TantQue") {
            let span = self.advance().span;
            let condition = self.parse_expression()?;
            if !self.keyword("Faire") {
                return Err(Diagnostic::parser(
                    "Expected 'faire' after the TantQue condition",
                    self.current().span,
                ));
            }
            self.advance();
            self.skip_newlines();
            let body = self.parse_block_until(&["FinTantQue"], "FinTantQue")?;
            if !self.keyword("FinTantQue") {
                return Err(Diagnostic::parser(
                    "Expected 'FinTantQue' to terminate the loop",
                    self.current().span,
                ));
            }
            self.advance();
            return Ok(Statement::WhileStatement {
                condition,
                body,
                span,
            });
        }
        if self.keyword("Repeter") {
            let span = self.advance().span;
            self.skip_newlines();
            let body = self.parse_block_until(&["Jusqua", "Jusqu'a"], "Jusqua")?;
            if !self.keyword("Jusqua") && !self.keyword("Jusqu'a") {
                return Err(Diagnostic::parser(
                    "Expected 'Jusqua' or \"Jusqu'a\" after the Repeter body",
                    self.current().span,
                ));
            }
            self.advance();
            let condition = self.parse_expression()?;
            return Ok(Statement::RepeatUntilStatement {
                body,
                condition,
                span,
            });
        }
        if !self.identifier() {
            return Err(Diagnostic::parser(
                "Expected an assignment or 'Ecrire'",
                self.current().span,
            ));
        }
        if self
            .tokens
            .get(self.index + 1)
            .map(|token| token.kind == TokenKind::LeftParen)
            .unwrap_or(false)
        {
            let name = self.advance().text.clone();
            let span = self.previous().span;
            self.advance();
            let mut arguments = Vec::new();
            if !self.check(TokenKind::RightParen) {
                loop {
                    arguments.push(self.parse_expression()?);
                    if self.check(TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
            }
            self.consume(
                TokenKind::RightParen,
                "Expected ')' after procedure arguments",
            )?;
            return Ok(Statement::ProcedureCall {
                name,
                arguments,
                span,
            });
        }
        let target = self.advance().text.clone();
        let span = self.previous().span;
        let target = if self.check(TokenKind::LeftBracket) {
            self.advance();
            let mut indexes = Vec::new();
            loop {
                indexes.push(self.parse_expression()?);
                if self.check(TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
            self.consume(TokenKind::RightBracket, "Expected ']' after array indexes")?;
            if self.check(TokenKind::Dot) {
                self.advance();
                if !self.identifier() {
                    return Err(Diagnostic::parser(
                        "Expected a structure field name",
                        self.current().span,
                    ));
                }
                let mut field = self.advance().text.clone();
                while self.check(TokenKind::Dot) {
                    self.advance();
                    if !self.identifier() {
                        return Err(Diagnostic::parser(
                            "Expected a structure field name",
                            self.current().span,
                        ));
                    }
                    field.push('.');
                    field.push_str(&self.advance().text);
                }
                AssignmentTarget::ArrayElementField {
                    name: target,
                    indexes,
                    field,
                    span,
                }
            } else {
                AssignmentTarget::ArrayElement {
                    name: target,
                    indexes,
                    span,
                }
            }
        } else if self.check(TokenKind::Dot) {
            self.advance();
            if !self.identifier() {
                return Err(Diagnostic::parser(
                    "Expected a structure field name",
                    self.current().span,
                ));
            }
            let mut field = self.advance().text.clone();
            while self.check(TokenKind::Dot) {
                self.advance();
                if !self.identifier() {
                    return Err(Diagnostic::parser(
                        "Expected a structure field name",
                        self.current().span,
                    ));
                }
                field.push('.');
                field.push_str(&self.advance().text);
            }
            AssignmentTarget::StructField {
                name: target,
                field,
                span,
            }
        } else {
            AssignmentTarget::Variable(target)
        };
        if self.check(TokenKind::EqualEqual) {
            return Err(Diagnostic::parser(
                "'==' is a comparison operator and cannot be used for assignment",
                self.current().span,
            ));
        }
        self.consume(TokenKind::Equal, "Expected '=' in an assignment")?;
        let value = self.parse_expression()?;
        Ok(Statement::Assignment {
            target,
            value,
            span,
        })
    }

    fn is_selection_case_start(&self) -> bool {
        let mut i = self.index;
        while i < self.tokens.len()
            && self.tokens[i].kind != TokenKind::Newline
            && self.tokens[i].kind != TokenKind::EndOfFile
        {
            if self.tokens[i].kind == TokenKind::Colon {
                return true;
            }
            i += 1;
        }
        false
    }

    fn parse_block_until(
        &mut self,
        terminators: &[&str],
        expected: &str,
    ) -> Result<Vec<Statement>, Diagnostic> {
        let mut statements = Vec::new();
        loop {
            self.skip_newlines();
            if terminators
                .iter()
                .any(|terminator| self.keyword(terminator))
            {
                return Ok(statements);
            }
            if self.check(TokenKind::EndOfFile) {
                return Err(Diagnostic::parser(
                    format!("Expected '{}' to terminate the block", expected),
                    self.current().span,
                ));
            }
            if self.recovering && is_block_terminator(&self.current().text) {
                return Err(Diagnostic::parser(
                    format!("Expected '{}' to terminate the block", expected),
                    self.current().span,
                ));
            }
            if let Some(statement) = self.parse_statement_recovering()? {
                statements.push(statement);
            }
        }
    }

    fn parse_expression(&mut self) -> Result<Expression, Diagnostic> {
        self.skip_expression_newlines();
        let expression = self.parse_or()?;
        self.skip_expression_newlines();
        Ok(expression)
    }
    fn parse_or(&mut self) -> Result<Expression, Diagnostic> {
        let mut left = self.parse_and()?;
        loop {
            self.skip_expression_newlines();
            if !self.keyword("OU") {
                break;
            }
            let op_span = self.advance().span;
            let right = self.parse_and()?;
            left = Expression::Binary {
                left: Box::new(left),
                operator: BinaryOperator::Or,
                right: Box::new(right),
                span: op_span,
            };
        }
        Ok(left)
    }
    fn parse_and(&mut self) -> Result<Expression, Diagnostic> {
        let mut left = self.parse_comparison()?;
        loop {
            self.skip_expression_newlines();
            if !self.keyword("ET") {
                break;
            }
            let op_span = self.advance().span;
            let right = self.parse_comparison()?;
            left = Expression::Binary {
                left: Box::new(left),
                operator: BinaryOperator::And,
                right: Box::new(right),
                span: op_span,
            };
        }
        Ok(left)
    }
    fn parse_comparison(&mut self) -> Result<Expression, Diagnostic> {
        let mut left = self.parse_additive()?;
        loop {
            self.skip_expression_newlines();
            if self.check(TokenKind::Equal) {
                return Err(Diagnostic::parser(
                    "Equality comparison uses '=='; single '=' is assignment",
                    self.current().span,
                ));
            }
            let operator = if self.check(TokenKind::EqualEqual) {
                Some(BinaryOperator::Equal)
            } else if self.check(TokenKind::NotEqual) {
                Some(BinaryOperator::NotEqual)
            } else if self.check(TokenKind::Less) {
                Some(BinaryOperator::Less)
            } else if self.check(TokenKind::Greater) {
                Some(BinaryOperator::Greater)
            } else if self.check(TokenKind::LessEqual) {
                Some(BinaryOperator::LessEqual)
            } else if self.check(TokenKind::GreaterEqual) {
                Some(BinaryOperator::GreaterEqual)
            } else {
                None
            };
            if let Some(op) = operator {
                let span = self.advance().span;
                let right = self.parse_additive()?;
                left = Expression::Binary {
                    left: Box::new(left),
                    operator: op,
                    right: Box::new(right),
                    span,
                };
            } else {
                break;
            }
        }
        Ok(left)
    }
    fn parse_additive(&mut self) -> Result<Expression, Diagnostic> {
        let mut left = self.parse_multiplicative()?;
        loop {
            self.skip_expression_newlines();
            let operator = if self.check(TokenKind::Plus) {
                Some(BinaryOperator::Add)
            } else if self.check(TokenKind::Minus) {
                Some(BinaryOperator::Subtract)
            } else {
                None
            };
            if let Some(op) = operator {
                let span = self.advance().span;
                let right = self.parse_multiplicative()?;
                left = Expression::Binary {
                    left: Box::new(left),
                    operator: op,
                    right: Box::new(right),
                    span,
                };
            } else {
                break;
            }
        }
        Ok(left)
    }
    fn parse_multiplicative(&mut self) -> Result<Expression, Diagnostic> {
        let mut left = self.parse_unary()?;
        loop {
            self.skip_expression_newlines();
            let operator = if self.check(TokenKind::Star) {
                Some(BinaryOperator::Multiply)
            } else if self.check(TokenKind::Slash) {
                Some(BinaryOperator::Divide)
            } else if self.keyword("DIV") {
                Some(BinaryOperator::IntegerDivide)
            } else if self.keyword("MOD") {
                Some(BinaryOperator::Modulo)
            } else if self.check(TokenKind::Percent) {
                Some(BinaryOperator::PercentModulo)
            } else {
                None
            };
            if let Some(op) = operator {
                let span = self.advance().span;
                let right = self.parse_unary()?;
                left = Expression::Binary {
                    left: Box::new(left),
                    operator: op,
                    right: Box::new(right),
                    span,
                };
            } else {
                break;
            }
        }
        Ok(left)
    }
    fn parse_unary(&mut self) -> Result<Expression, Diagnostic> {
        self.skip_expression_newlines();
        if self.check(TokenKind::Minus) {
            let span = self.advance().span;
            let operand = self.parse_unary()?;
            return Ok(Expression::Unary {
                operator: UnaryOperator::Negate,
                operand: Box::new(operand),
                span,
            });
        }
        if self.keyword("NON") {
            let span = self.advance().span;
            let operand = self.parse_unary()?;
            return Ok(Expression::Unary {
                operator: UnaryOperator::Not,
                operand: Box::new(operand),
                span,
            });
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<Expression, Diagnostic> {
        let left = self.parse_primary()?;
        self.skip_expression_newlines();
        if self.check(TokenKind::Caret) {
            let span = self.advance().span;
            // Parsing the right operand as unary makes exponentiation right-associative
            // and allows expressions such as 2 ^ -2.
            let right = self.parse_unary()?;
            Ok(Expression::Binary {
                left: Box::new(left),
                operator: BinaryOperator::Power,
                right: Box::new(right),
                span,
            })
        } else {
            Ok(left)
        }
    }
    fn parse_primary(&mut self) -> Result<Expression, Diagnostic> {
        self.skip_expression_newlines();
        let token = self.advance().clone();
        match token.kind {
            TokenKind::Integer => token
                .text
                .parse::<i64>()
                .map(Expression::Integer)
                .map_err(|_| Diagnostic::parser("Invalid integer literal", token.span)),
            TokenKind::Real => token
                .text
                .parse::<f64>()
                .map(Expression::Real)
                .map_err(|_| Diagnostic::parser("Invalid real literal", token.span)),
            TokenKind::String => Ok(Expression::String(token.text)),
            TokenKind::Character => Ok(Expression::Character(
                token.text.chars().next().unwrap_or('\0'),
            )),
            TokenKind::Identifier => {
                if self.check(TokenKind::Dot) {
                    self.advance();
                    if !self.identifier() {
                        return Err(Diagnostic::parser(
                            "Expected a structure field name",
                            self.current().span,
                        ));
                    }
                    let mut field = self.advance().text.clone();
                    while self.check(TokenKind::Dot) {
                        self.advance();
                        if !self.identifier() {
                            return Err(Diagnostic::parser(
                                "Expected a structure field name",
                                self.current().span,
                            ));
                        }
                        field.push('.');
                        field.push_str(&self.advance().text);
                    }
                    Ok(Expression::StructField {
                        name: token.text,
                        field,
                        span: token.span,
                    })
                } else if self.check(TokenKind::LeftBracket) {
                    self.advance();
                    let mut indexes = Vec::new();
                    loop {
                        indexes.push(self.parse_expression()?);
                        if self.check(TokenKind::Comma) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    self.consume(TokenKind::RightBracket, "Expected ']' after array indexes")?;
                    if self.check(TokenKind::Dot) {
                        self.advance();
                        if !self.identifier() {
                            return Err(Diagnostic::parser(
                                "Expected a structure field name",
                                self.current().span,
                            ));
                        }
                        let mut field = self.advance().text.clone();
                        while self.check(TokenKind::Dot) {
                            self.advance();
                            if !self.identifier() {
                                return Err(Diagnostic::parser(
                                    "Expected a structure field name",
                                    self.current().span,
                                ));
                            }
                            field.push('.');
                            field.push_str(&self.advance().text);
                        }
                        Ok(Expression::ArrayElementField {
                            name: token.text,
                            indexes,
                            field,
                            span: token.span,
                        })
                    } else {
                        Ok(Expression::ArrayAccess {
                            name: token.text,
                            indexes,
                            span: token.span,
                        })
                    }
                } else if self.check(TokenKind::LeftParen) {
                    self.advance();
                    self.skip_expression_newlines();
                    let mut arguments = Vec::new();
                    if !self.check(TokenKind::RightParen) {
                        loop {
                            arguments.push(self.parse_expression()?);
                            if self.check(TokenKind::Comma) {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.skip_expression_newlines();
                    self.consume(
                        TokenKind::RightParen,
                        "Expected ')' after function arguments",
                    )?;
                    Ok(Expression::Call {
                        name: token.text,
                        arguments,
                        span: token.span,
                    })
                } else {
                    Ok(Expression::Variable {
                        name: token.text,
                        span: token.span,
                    })
                }
            }
            TokenKind::Keyword if token.text.eq_ignore_ascii_case("VRAI") => {
                Ok(Expression::Boolean(true))
            }
            TokenKind::Keyword if token.text.eq_ignore_ascii_case("EOF") => {
                self.consume(TokenKind::LeftParen, "Expected '(' after EOF")?;
                self.skip_expression_newlines();
                if !self.identifier() {
                    return Err(Diagnostic::parser(
                        "EOF requires a file variable",
                        self.current().span,
                    ));
                }
                let name = self.advance().text.clone();
                self.skip_expression_newlines();
                self.consume(TokenKind::RightParen, "Expected ')' after EOF file")?;
                Ok(Expression::EOF {
                    file: name,
                    span: token.span,
                })
            }
            TokenKind::Keyword if token.text.eq_ignore_ascii_case("FAUX") => {
                Ok(Expression::Boolean(false))
            }
            TokenKind::Keyword
                if matches!(
                    token.text.to_ascii_lowercase().as_str(),
                    "entier" | "reel" | "chaine" | "booleen" | "caractere"
                ) =>
            {
                if self.check(TokenKind::LeftParen) {
                    self.advance();
                    self.skip_expression_newlines();
                    let mut arguments = Vec::new();
                    if !self.check(TokenKind::RightParen) {
                        loop {
                            arguments.push(self.parse_expression()?);
                            if self.check(TokenKind::Comma) {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.skip_expression_newlines();
                    self.consume(
                        TokenKind::RightParen,
                        "Expected ')' after built-in arguments",
                    )?;
                    Ok(Expression::Call {
                        name: token.text,
                        arguments,
                        span: token.span,
                    })
                } else {
                    Err(Diagnostic::parser(
                        "Type names cannot be used as expressions",
                        token.span,
                    ))
                }
            }
            TokenKind::LeftParen => {
                let expression = self.parse_expression()?;
                self.consume(TokenKind::RightParen, "Expected ')'")?;
                Ok(expression)
            }
            _ => Err(Diagnostic::parser("Expected an expression", token.span)),
        }
    }
}

fn is_block_terminator(text: &str) -> bool {
    [
        "FinSi",
        "FinPour",
        "FinTantQue",
        "Jusqua",
        "Jusqu'a",
        "FinSelon",
        "Attraper",
        "Finalement",
        "FinEssayer",
        "FinProcedure",
        "FinFonction",
        "FinStruct",
        "Fin",
        "Sinon",
    ]
    .iter()
    .any(|keyword| text.eq_ignore_ascii_case(keyword))
}

fn is_expected_recovery_end(expected: &str, actual: &str) -> bool {
    actual.eq_ignore_ascii_case(expected)
        || expected.eq_ignore_ascii_case("Jusqua") && actual.eq_ignore_ascii_case("Jusqu'a")
}

fn is_top_level_boundary(text: &str) -> bool {
    [
        "Importer",
        "Types",
        "Constantes",
        "Variables",
        "Debut",
        "Procedure",
        "Fonction",
        "Fin",
    ]
    .iter()
    .any(|keyword| text.eq_ignore_ascii_case(keyword))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn recover(source: &str) -> RecoverableParse {
        let tokens = Lexer::new(source).tokenize().unwrap();
        Parser::new(tokens).parse_recovering()
    }

    #[test]
    fn collects_independent_statement_errors_and_retains_valid_following_statements() {
        let parsed = recover(
            "Algorithme Recovery\nDebut\nx =\nEcrire(\"kept one\")\ny =\nEcrire(\"kept two\")\nFin",
        );
        assert_eq!(parsed.diagnostics.len(), 2);
        assert!(
            parsed
                .diagnostics
                .iter()
                .all(|diagnostic| diagnostic.category == "Syntax error")
        );
        assert_eq!(parsed.program().statements.len(), 2);
        assert!(parsed.into_program().is_err());
    }

    #[test]
    fn missing_expression_does_not_turn_the_bad_statement_into_an_ast_node() {
        let parsed = recover("Algorithme Recovery\nDebut\nx =\nEcrire(1)\nFin");
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(parsed.program().statements.len(), 1);
        assert!(matches!(
            parsed.program().statements[0],
            Statement::Write { .. }
        ));
    }

    #[test]
    fn missing_delimiter_is_reported_and_eof_terminates_recovery() {
        let parsed = recover("Algorithme Recovery\nDebut\nEcrire(1\nFin");
        assert!(!parsed.diagnostics.is_empty());
        assert!(
            parsed
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("Expected ')'"))
        );
    }

    #[test]
    fn nested_conditional_retains_valid_statements_around_bad_statement() {
        let parsed = recover(
            "Algorithme Recovery\nDebut\nSi VRAI Alors\nx =\nEcrire(\"kept\")\nFinSi\nEcrire(\"outside\")\nFin",
        );
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(parsed.program().statements.len(), 2);
        match &parsed.program().statements[0] {
            Statement::IfStatement { then_body, .. } => {
                assert_eq!(then_body.len(), 1);
                assert!(matches!(then_body[0], Statement::Write { .. }));
            }
            _ => panic!("expected conditional"),
        }
    }

    #[test]
    fn nested_loop_recovery_preserves_loop_closers_and_following_statement() {
        let parsed = recover(
            "Algorithme Recovery\nVariables\ni, j: entier\nDebut\nPour i De 1 A 2 Faire\nPour j De 1 A 2 Faire\nx =\nEcrire(i + j)\nFinPour\nFinPour\nEcrire(\"after\")\nFin",
        );
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(parsed.program().statements.len(), 2);
        match &parsed.program().statements[0] {
            Statement::ForStatement { body, .. } => match &body[0] {
                Statement::ForStatement { body, .. } => assert_eq!(body.len(), 1),
                _ => panic!("expected nested loop"),
            },
            _ => panic!("expected loop"),
        }
    }

    #[test]
    fn try_catch_finally_sections_survive_statement_recovery() {
        let parsed = recover(
            "Algorithme Recovery\nDebut\nEssayer\nx =\nEcrire(1)\nAttraper\nEcrire(2)\nFinalement\nEcrire(3)\nFinEssayer\nEcrire(4)\nFin",
        );
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(parsed.program().statements.len(), 2);
        match &parsed.program().statements[0] {
            Statement::TryCatch {
                try_body,
                catch_body,
                finally_body,
                ..
            } => {
                assert_eq!(try_body.len(), 1);
                assert_eq!(catch_body.as_ref().unwrap().len(), 1);
                assert_eq!(finally_body.as_ref().unwrap().len(), 1);
            }
            _ => panic!("expected try/catch/finally statement"),
        }
    }

    #[test]
    fn malformed_constant_does_not_discard_later_constant_or_program_body() {
        let parsed =
            recover("Algorithme Recovery\nConstantes\nBAD =\nGOOD = 2\nDebut\nEcrire(GOOD)\nFin");
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(parsed.program().constants.len(), 1);
        assert_eq!(parsed.program().constants[0].name, "GOOD");
        assert_eq!(parsed.program().statements.len(), 1);
    }

    #[test]
    fn malformed_variable_and_procedure_do_not_discard_later_declarations() {
        let parsed = recover(
            "Algorithme Recovery\nVariables\nbad entier\ngood: entier\nProcedure Broken(\nDebut\nEcrire(1)\nFinProcedure\nProcedure Kept()\nDebut\nEcrire(2)\nFinProcedure\nFonction KeptFunction(): entier\nDebut\nKeptFunction = 3\nFinFonction\nDebut\nEcrire(good)\nFin",
        );
        assert!(parsed.diagnostics.len() >= 2);
        assert_eq!(parsed.program().variables.len(), 1);
        assert_eq!(parsed.program().variables[0].names[0].name, "good");
        assert_eq!(parsed.program().procedures.len(), 1);
        assert_eq!(parsed.program().procedures[0].name, "Kept");
        assert_eq!(parsed.program().functions.len(), 1);
        assert_eq!(parsed.program().functions[0].name, "KeptFunction");
        assert_eq!(parsed.program().statements.len(), 1);
    }

    #[test]
    fn missing_block_terminator_reports_error_without_fabricating_block_node() {
        let parsed = recover("Algorithme Recovery\nDebut\nSi VRAI Alors\nEcrire(1)\nFin");
        assert!(!parsed.diagnostics.is_empty());
        assert!(parsed.program().statements.is_empty());
    }

    #[test]
    fn lexical_diagnostics_prevent_parsing_recovered_token_gaps() {
        let lexed =
            Lexer::new("Algorithme Recovery\nDebut\n@\nEcrire(1)\nFin").tokenize_recovering();
        let lexical_count = lexed.diagnostics.len();
        let parsed = Parser::parse_lexed_recovering(lexed, false);
        assert_eq!(parsed.diagnostics.len(), lexical_count);
        assert!(parsed.program().statements.is_empty());
    }

    #[test]
    fn valid_source_produces_the_same_ast_and_can_be_extracted() {
        let source = "Algorithme Same\nVariables\nx: entier\nDebut\nx = 1 + 2\nEcrire(x)\nFin";
        let strict = Parser::new(Lexer::new(source).tokenize().unwrap())
            .parse()
            .unwrap();
        let recovered = recover(source);
        assert!(recovered.diagnostics.is_empty());
        assert_eq!(recovered.program(), &strict);
        assert_eq!(recovered.into_program().unwrap(), strict);
    }

    #[test]
    fn parses_standalone_program_without_and_with_algorithme_header() {
        let without_header = "Variables\nx: entier\nDebut\nx = 42\nEcrire(x)\nFin";
        let parsed = Parser::new(Lexer::new(without_header).tokenize().unwrap())
            .parse()
            .expect("headerless standalone program should parse");
        assert_eq!(parsed.name, "");
        assert_eq!(parsed.variables.len(), 1);
        assert_eq!(parsed.statements.len(), 2);

        let recovered = recover(without_header);
        assert!(recovered.diagnostics.is_empty());
        assert_eq!(recovered.program(), &parsed);

        let with_header = "Algorithme Named\nVariables\nx: entier\nDebut\nx = 42\nEcrire(x)\nFin";
        let parsed_named = Parser::new(Lexer::new(with_header).tokenize().unwrap())
            .parse()
            .expect("headered standalone program should parse");
        assert_eq!(parsed_named.name, "Named");
        assert_eq!(parsed_named.variables.len(), 1);
        assert_eq!(parsed_named.statements.len(), 2);
    }

    #[test]
    fn parses_module_without_and_with_algorithme_header() {
        let without_header =
            "Fonction Double(n: entier): entier\nDebut\nDouble = n * 2\nFinFonction";
        let parsed = Parser::new(Lexer::new(without_header).tokenize().unwrap())
            .parse_module()
            .expect("headerless module should parse");
        assert_eq!(parsed.name, "_module");
        assert_eq!(parsed.functions.len(), 1);
        assert!(parsed.statements.is_empty());

        let with_header = "Algorithme MathMod\nFonction Double(n: entier): entier\nDebut\nDouble = n * 2\nFinFonction";
        let parsed_named = Parser::new(Lexer::new(with_header).tokenize().unwrap())
            .parse_module()
            .expect("headered module should parse");
        assert_eq!(parsed_named.name, "MathMod");
        assert_eq!(parsed_named.functions.len(), 1);
        assert!(parsed_named.statements.is_empty());
    }

    #[test]
    fn parses_headerless_declaration_only_files_without_requiring_debut() {
        let proc_only = "Procedure Hello()\ndebut\n    Ecrire(\"Hello World\")\nfin";
        let parsed = Parser::new(Lexer::new(proc_only).tokenize().unwrap())
            .parse()
            .expect("headerless procedure-only file should parse");
        assert_eq!(parsed.name, "");
        assert_eq!(parsed.procedures.len(), 1);
        assert!(parsed.statements.is_empty());

        let recovered = recover(proc_only);
        assert!(recovered.diagnostics.is_empty());
        assert_eq!(recovered.program(), &parsed);

        let vars_only = "Variables\nx: entier";
        let parsed_vars = Parser::new(Lexer::new(vars_only).tokenize().unwrap())
            .parse()
            .expect("headerless declaration-only file should parse");
        assert_eq!(parsed_vars.variables.len(), 1);
        assert!(parsed_vars.statements.is_empty());
    }

    #[test]
    fn preserves_header_and_block_syntax_errors_when_header_is_optional() {
        let missing_name = Parser::new(
            Lexer::new("Algorithme\nDebut\nEcrire(1)\nFin")
                .tokenize()
                .unwrap(),
        )
        .parse()
        .unwrap_err();
        assert!(
            missing_name
                .message
                .contains("Expected a program name after 'Algorithme'")
        );

        let headered_missing_debut = Parser::new(
            Lexer::new("Algorithme Incomplete\nVariables\nx: entier")
                .tokenize()
                .unwrap(),
        )
        .parse()
        .unwrap_err();
        assert!(headered_missing_debut.message.contains("Expected 'Debut'"));

        let stray_token = Parser::new(Lexer::new("Ecrire(1)").tokenize().unwrap())
            .parse()
            .unwrap_err();
        assert!(stray_token.message.contains("Expected 'Debut'"));

        let missing_fin = Parser::new(Lexer::new("Debut\nEcrire(1)").tokenize().unwrap())
            .parse()
            .unwrap_err();
        assert!(
            missing_fin
                .message
                .contains("Expected 'Fin' at the end of the main block")
        );

        let trailing = Parser::new(
            Lexer::new("Debut\nEcrire(1)\nFin\nEcrire(2)")
                .tokenize()
                .unwrap(),
        )
        .parse()
        .unwrap_err();
        assert!(trailing.message.contains("Unexpected content after 'Fin'"));

        let empty = Parser::new(Lexer::new("").tokenize().unwrap())
            .parse()
            .unwrap_err();
        assert!(empty.message.contains("Expected 'Debut'"));
    }
}
