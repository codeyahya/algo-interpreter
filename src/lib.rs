pub mod ast;
pub mod builtins;
pub mod cli;
pub mod diagnostics;
pub mod files;
pub mod interpreter;
pub mod lexer;
pub mod lsp;
pub mod modules;
pub mod parser;
pub mod semantic;
pub mod source_positions;
pub mod types;

pub use diagnostics::Diagnostic;
pub use interpreter::{
    ExecutionOutput, IOHandler, execute, execute_in_directory, execute_with_io,
    execute_with_io_in_directory,
};

use lexer::Lexer;
use parser::Parser;

pub fn analyze_source(source: &str) -> Vec<Diagnostic> {
    let mut lexer = Lexer::new(source);
    match lexer.tokenize() {
        Err(diagnostic) => vec![diagnostic],
        Ok(tokens) => match Parser::new(tokens).parse() {
            Err(diagnostic) => vec![diagnostic],
            Ok(program) => semantic::analyze(&program),
        },
    }
}

pub fn parse_source(source: &str) -> Result<ast::Program, Diagnostic> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;
    Parser::new(tokens).parse()
}

pub fn execute_source_with_io(source: &str, io: &mut dyn IOHandler) -> Result<(), Vec<Diagnostic>> {
    match parse_source(source) {
        Err(diagnostic) => Err(vec![diagnostic]),
        Ok(program) => {
            let diagnostics = semantic::analyze(&program);
            if !diagnostics.is_empty() {
                return Err(diagnostics);
            }
            execute_with_io(&program, io).map_err(|diagnostic| vec![diagnostic])
        }
    }
}
