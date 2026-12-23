mod environment;
mod evaluator;
mod native;
mod value;

pub use native::{
    MANIFEST_SCHEMA_VERSION, NativeContext, NativeManifestEntry, NativeMetadata,
    NativeModuleManifest, NativeRegistry, NativeSignature, format_declared_type,
};
pub(crate) use value::ArrayValue;
pub use value::{StructValue, Value};

use crate::ast::Program;
use crate::diagnostics::Diagnostic;
use std::io::{self, BufRead};
use std::path::Path;

pub trait IOHandler {
    fn write_line(&mut self, text: &str) -> Result<(), Diagnostic>;
    fn read_line(&mut self) -> Result<Option<String>, Diagnostic>;
}

#[derive(Debug, Default)]
pub struct ExecutionOutput {
    pub lines: Vec<String>,
}

impl IOHandler for ExecutionOutput {
    fn write_line(&mut self, text: &str) -> Result<(), Diagnostic> {
        self.lines.push(text.to_string());
        Ok(())
    }
    fn read_line(&mut self) -> Result<Option<String>, Diagnostic> {
        Err(Diagnostic::runtime(
            "No input handler is available",
            crate::lexer::Span::new(0, 0),
        ))
    }
}

pub struct ConsoleIO;
impl IOHandler for ConsoleIO {
    fn write_line(&mut self, text: &str) -> Result<(), Diagnostic> {
        println!("{}", text);
        Ok(())
    }
    fn read_line(&mut self) -> Result<Option<String>, Diagnostic> {
        let stdin = io::stdin();
        let mut line = String::new();
        stdin.lock().read_line(&mut line).map_err(|error| {
            Diagnostic::runtime(
                format!("Could not read input: {}", error),
                crate::lexer::Span::new(0, 0),
            )
        })?;
        if line.is_empty() {
            Ok(None)
        } else {
            Ok(Some(line))
        }
    }
}

pub fn execute(program: &Program) -> Result<(), Diagnostic> {
    execute_with_io(program, &mut ConsoleIO)
}

pub fn execute_with_io(program: &Program, io: &mut dyn IOHandler) -> Result<(), Diagnostic> {
    let working_directory = std::env::current_dir().map_err(|error| {
        Diagnostic::runtime(
            format!(
                "Could not determine the current working directory: {}",
                error
            ),
            crate::lexer::Span::new(0, 0),
        )
    })?;
    execute_with_io_in_directory(program, io, &working_directory)
}

pub fn execute_in_directory(program: &Program, working_directory: &Path) -> Result<(), Diagnostic> {
    execute_with_io_in_directory(program, &mut ConsoleIO, working_directory)
}

pub fn execute_with_io_in_directory(
    program: &Program,
    io: &mut dyn IOHandler,
    working_directory: &Path,
) -> Result<(), Diagnostic> {
    evaluator::execute(program, io, working_directory, &NativeRegistry::new())
}

/// Execute a program with host-registered native functions. Native calls and callbacks run
/// synchronously on the interpreter thread; external concurrent work must marshal events there.
pub fn execute_with_native_registry(
    program: &Program,
    io: &mut dyn IOHandler,
    working_directory: &Path,
    natives: &NativeRegistry,
) -> Result<(), Diagnostic> {
    evaluator::execute(program, io, working_directory, natives)
}
