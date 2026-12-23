use super::environment::Environment;
use super::native::NativeCallbackAction;
use super::value::Value;
use super::{IOHandler, NativeContext, NativeRegistry};
use crate::ast::{
    AssignmentTarget, BinaryOperator, Expression, FunctionDeclaration, ProcedureDeclaration,
    Program, Statement, StructDeclaration, UnaryOperator,
};
use crate::diagnostics::Diagnostic;
use crate::files::{FileManager, FileMode};
use crate::types::{ArrayElementType, DeclaredType, SimpleType};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const MAX_RECURSION_DEPTH: usize = 64;

struct FunctionFrame {
    name: String,
    return_type: DeclaredType,
    return_value: Option<Value>,
}

struct Runtime {
    environment: Environment,
    procedures: HashMap<String, ProcedureDeclaration>,
    functions: HashMap<String, FunctionDeclaration>,
    function_frames: Vec<FunctionFrame>,
    recursion_depth: usize,
    structs: HashMap<String, StructDeclaration>,
    files: FileManager,
    working_directory: PathBuf,
    natives: NativeRegistry,
}

impl Runtime {
    fn declare_initialized(&mut self, name: &str, ty: DeclaredType, span: crate::lexer::Span) {
        self.environment.declare(name, ty.clone());
        match ty {
            DeclaredType::Struct(type_name) => {
                let _ = self.environment.assign(
                    name,
                    make_struct_value(&type_name, &self.structs),
                    span,
                );
            }
            DeclaredType::Array(array_type) => {
                if let ArrayElementType::Struct(type_name) = &array_type.element_type {
                    if let Ok(Value::Array(mut array)) = self.environment.get(name, span) {
                        for item in &mut array.elements {
                            *item = Some(make_struct_value(type_name, &self.structs));
                        }
                        let _ = self.environment.assign(name, Value::Array(array), span);
                    }
                }
            }
            _ => {}
        }
    }

    fn new(program: &Program, working_directory: &Path, natives: &NativeRegistry) -> Self {
        let structs: HashMap<String, StructDeclaration> = program
            .struct_declarations
            .iter()
            .map(|declaration| (declaration.name.to_ascii_lowercase(), declaration.clone()))
            .collect();
        let mut environment = Environment::default();
        for declaration in &program.variables {
            for name in &declaration.names {
                environment.declare(&name.name, declaration.type_name.clone());
                if let DeclaredType::Struct(type_name) = &declaration.type_name {
                    let value = make_struct_value(type_name, &structs);
                    let _ = environment.assign(&name.name, value, name.span);
                } else if let DeclaredType::Array(array_type) = &declaration.type_name {
                    if let ArrayElementType::Struct(type_name) = &array_type.element_type {
                        if let Ok(Value::Array(mut array)) = environment.get(&name.name, name.span)
                        {
                            for element in &mut array.elements {
                                *element = Some(make_struct_value(type_name, &structs));
                            }
                            let _ = environment.assign(&name.name, Value::Array(array), name.span);
                        }
                    }
                }
            }
        }
        Self {
            environment,
            procedures: program
                .procedures
                .iter()
                .map(|procedure| (procedure.name.clone(), procedure.clone()))
                .collect(),
            functions: program
                .functions
                .iter()
                .map(|function| (function.name.clone(), function.clone()))
                .collect(),
            function_frames: Vec::new(),
            recursion_depth: 0,
            structs,
            files: FileManager::default(),
            working_directory: working_directory.to_path_buf(),
            natives: natives.clone(),
        }
    }
}

fn make_struct_value(type_name: &str, structs: &HashMap<String, StructDeclaration>) -> Value {
    let mut fields = HashMap::new();
    if let Some(decl) = structs.get(&type_name.to_ascii_lowercase()) {
        for field in &decl.fields {
            let value = match &field.type_name {
                DeclaredType::Struct(name) => make_struct_value(name, structs),
                DeclaredType::Simple(SimpleType::Integer) => Value::Integer(0),
                DeclaredType::Simple(SimpleType::Real) => Value::Real(0.0),
                DeclaredType::Simple(SimpleType::String) => Value::String(String::new()),
                DeclaredType::Simple(SimpleType::Boolean) => Value::Boolean(false),
                DeclaredType::Simple(SimpleType::Character) => Value::Character('\0'),
                DeclaredType::Array(ty) => {
                    let mut array = super::value::ArrayValue::new(ty.clone());
                    if let ArrayElementType::Struct(name) = &ty.element_type {
                        for item in &mut array.elements {
                            *item = Some(make_struct_value(name, structs));
                        }
                    }
                    Value::Array(array)
                }
                DeclaredType::TextFile => Value::TextFile(String::new()),
                DeclaredType::BinaryFile(name) => Value::BinaryFile(name.clone()),
            };
            fields.insert(field.name.to_ascii_lowercase(), value);
        }
    }
    Value::Struct(super::value::StructValue {
        type_name: type_name.to_string(),
        fields,
    })
}

pub fn execute(
    program: &Program,
    io: &mut dyn IOHandler,
    working_directory: &Path,
    natives: &NativeRegistry,
) -> Result<(), Diagnostic> {
    if let Some(import) = program.imports.first() {
        return Err(Diagnostic::import(
            "Importer declarations require path-aware module loading",
            import.span,
        ));
    }
    let mut runtime = Runtime::new(program, working_directory, natives);
    for constant in &program.constants {
        let value = evaluate(&constant.value, &mut runtime, io)?;
        let ty = match &value {
            Value::Integer(_) => DeclaredType::Simple(SimpleType::Integer),
            Value::Real(_) => DeclaredType::Simple(SimpleType::Real),
            Value::String(_) => DeclaredType::Simple(SimpleType::String),
            Value::Boolean(_) => DeclaredType::Simple(SimpleType::Boolean),
            Value::Character(_) => DeclaredType::Simple(SimpleType::Character),
            _ => {
                return Err(Diagnostic::type_error(
                    "Constants must have scalar values",
                    constant.span,
                ));
            }
        };
        runtime
            .environment
            .declare_constant(&constant.name, value, ty);
    }
    for statement in &program.statements {
        execute_statement(statement, &mut runtime, io)?;
    }
    Ok(())
}

fn execute_statement(
    statement: &Statement,
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
) -> Result<(), Diagnostic> {
    match statement {
        Statement::Assignment {
            target,
            value,
            span,
        } => {
            let value = evaluate(value, runtime, io)?;
            match target {
                AssignmentTarget::Variable(name) => {
                    if let Some(frame) = runtime.function_frames.last_mut() {
                        if frame.name == *name {
                            let value = coerce_value_for_declared_type(&frame.return_type, value);
                            if !declared_value_matches(&frame.return_type, &value) {
                                return Err(Diagnostic::type_error(
                                    format!(
                                        "Function '{}' return value does not match its declared return type",
                                        name
                                    ),
                                    *span,
                                ));
                            }
                            frame.return_value = Some(value.clone());
                            return Ok(());
                        }
                    }
                    runtime.environment.assign(name, value, *span)
                }
                AssignmentTarget::ArrayElement {
                    name,
                    indexes,
                    span: index_span,
                } => {
                    let mut evaluated = Vec::new();
                    for expression in indexes {
                        match evaluate(expression, runtime, io)? {
                            Value::Integer(index) => evaluated.push(index),
                            _ => {
                                return Err(Diagnostic::type_error(
                                    "Array indexes must evaluate to entier",
                                    *index_span,
                                ));
                            }
                        }
                    }
                    runtime
                        .environment
                        .assign_array_element(name, &evaluated, value, *span)
                }
                AssignmentTarget::ArrayElementField {
                    name,
                    indexes,
                    field,
                    span: field_span,
                } => assign_array_struct_field(
                    name,
                    indexes,
                    field,
                    value,
                    *field_span,
                    *span,
                    runtime,
                    io,
                ),
                AssignmentTarget::StructField {
                    name,
                    field,
                    span: field_span,
                } => {
                    let type_name = match runtime.environment.declared_type(name, *field_span)? {
                        DeclaredType::Struct(type_name) => type_name,
                        _ => {
                            return Err(Diagnostic::runtime(
                                format!("Variable '{}' is not a structure", name),
                                *field_span,
                            ));
                        }
                    };
                    let field_type =
                        runtime_field_type(&runtime.structs, &type_name, field, *field_span)?;
                    let value = coerce_value_for_declared_type(&field_type, value);
                    if !declared_value_matches(&field_type, &value) {
                        return Err(Diagnostic::type_error(
                            format!(
                                "Cannot assign incompatible value to field '{}.{}'",
                                name, field
                            ),
                            *span,
                        ));
                    }
                    runtime
                        .environment
                        .assign_struct_field(name, field, value, *span)
                }
            }
        }
        Statement::Write { arguments, span } => {
            if arguments.len() == 2 {
                if let Expression::Variable {
                    name: file_name, ..
                } = &arguments[0]
                {
                    if let Ok(DeclaredType::TextFile) =
                        runtime.environment.declared_type(file_name, *span)
                    {
                        let source = evaluate(&arguments[1], runtime, io)?;
                        return match source {
                            Value::String(text) => {
                                runtime.files.text_write(file_name, &text, *span)
                            }
                            _ => Err(Diagnostic::type_error(
                                "Text file write requires a chaine value",
                                *span,
                            )),
                        };
                    }
                    if let Ok(DeclaredType::BinaryFile(record_type)) =
                        runtime.environment.declared_type(file_name, *span)
                    {
                        let source = evaluate(&arguments[1], runtime, io)?;
                        return match source {
                            Value::Struct(value)
                                if value.type_name.eq_ignore_ascii_case(&record_type) =>
                            {
                                let declaration = runtime
                                    .structs
                                    .get(&record_type.to_ascii_lowercase())
                                    .ok_or_else(|| {
                                        Diagnostic::runtime(
                                            format!(
                                                "Unknown binary record structure '{}'",
                                                record_type
                                            ),
                                            *span,
                                        )
                                    })?;
                                let payload = serialize_struct(&value, declaration, *span)?;
                                runtime.files.binary_write_record(
                                    file_name,
                                    &record_type,
                                    &payload,
                                    *span,
                                )
                            }
                            Value::Struct(_) => Err(Diagnostic::type_error(
                                "Binary file record type is incompatible",
                                *span,
                            )),
                            _ => Err(Diagnostic::type_error(
                                "Binary file write requires a structure value",
                                *span,
                            )),
                        };
                    }
                }
            }
            let mut output = Vec::new();
            for argument in arguments {
                output.push(evaluate(argument, runtime, io)?.to_string());
            }
            io.write_line(&output.join(" ")).map_err(|mut error| {
                error.span = *span;
                error
            })
        }
        Statement::IfStatement {
            condition,
            then_body,
            else_body,
            span,
        } => {
            if require_boolean(evaluate(condition, runtime, io)?, *span)? {
                execute_block(then_body, runtime, io)
            } else {
                execute_block(else_body, runtime, io)
            }
        }
        Statement::Selection {
            selector,
            cases,
            else_body,
            ..
        } => {
            let selected = evaluate(selector, runtime, io)?;
            for case in cases {
                let mut matched = false;
                for value in &case.values {
                    if evaluate(value, runtime, io)? == selected {
                        matched = true;
                        break;
                    }
                }
                if matched {
                    return execute_block(&case.body, runtime, io);
                }
            }
            execute_block(else_body, runtime, io)
        }
        Statement::TryCatch {
            try_body,
            catch_body,
            finally_body,
            ..
        } => {
            let mut pending = match execute_block(try_body, runtime, io) {
                Ok(()) => None,
                Err(error) if error.is_catchable_runtime() => {
                    if let Some(catcher) = catch_body {
                        execute_block(catcher, runtime, io).err()
                    } else {
                        Some(error)
                    }
                }
                Err(error) => Some(error),
            };
            if let Some(finalizer) = finally_body {
                if let Err(cleanup_error) = execute_block(finalizer, runtime, io) {
                    if let Some(original) = pending.as_mut() {
                        original.message.push_str(&format!(
                            "; Finalement also failed: {}",
                            cleanup_error.message
                        ));
                    } else {
                        pending = Some(cleanup_error);
                    }
                }
            }
            match pending {
                Some(error) => Err(error),
                None => Ok(()),
            }
        }
        Statement::ForStatement {
            variable,
            start,
            end,
            step,
            body,
            span,
        } => execute_for(
            variable,
            start,
            end,
            step.as_ref(),
            body,
            runtime,
            io,
            *span,
        ),
        Statement::WhileStatement {
            condition,
            body,
            span,
        } => loop {
            if !require_boolean(evaluate(condition, runtime, io)?, *span)? {
                break Ok(());
            }
            execute_block(body, runtime, io)?;
        },
        Statement::RepeatUntilStatement {
            body,
            condition,
            span,
        } => loop {
            execute_block(body, runtime, io)?;
            if require_boolean(evaluate(condition, runtime, io)?, *span)? {
                break Ok(());
            }
        },
        Statement::Input { target, span } => {
            let (name, simple) = input_target_type(target, runtime, *span)?;
            let input = io.read_line().map_err(|mut error| {
                error.span = *span;
                error
            })?;
            let Some(input) = input else {
                return Err(Diagnostic::runtime(
                    "End-of-file reached while Lire was waiting for input",
                    *span,
                ));
            };
            let value = parse_input(&name, simple, &input, *span)?;
            match target {
                AssignmentTarget::Variable(variable) => {
                    runtime.environment.assign(variable, value, *span)
                }
                AssignmentTarget::ArrayElement { name, indexes, .. } => {
                    let indexes = evaluate_indexes(indexes, runtime, io, *span)?;
                    runtime
                        .environment
                        .assign_array_element(name, &indexes, value, *span)
                }
                AssignmentTarget::StructField { name, field, .. } => runtime
                    .environment
                    .assign_struct_field(name, field, value, *span),
                AssignmentTarget::ArrayElementField {
                    name,
                    indexes,
                    field,
                    ..
                } => assign_array_struct_field(
                    name, indexes, field, value, *span, *span, runtime, io,
                ),
            }
        }
        Statement::ProcedureCall {
            name,
            arguments,
            span,
        } => {
            if runtime.procedures.contains_key(name) {
                call_procedure(name, arguments, runtime, io, *span)
            } else if runtime.functions.contains_key(name) {
                call_function(name, arguments, runtime, io, *span).map(|_| ())
            } else if crate::builtins::is_mutating_call(name, arguments.len()) {
                execute_mutating_builtin(name, arguments, *span, runtime, io)
            } else if crate::builtins::is_builtin(name) {
                let mut argument_values = Vec::new();
                for argument in arguments {
                    argument_values.push(evaluate(argument, runtime, io)?);
                }
                crate::builtins::invoke(name, &argument_values, *span)
                    .unwrap_or_else(|| {
                        Err(Diagnostic::runtime(
                            format!("Unknown built-in function '{}'", name),
                            *span,
                        ))
                    })
                    .map(|_| ())
            } else if runtime.natives.get(name).is_some() {
                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    values.push(evaluate(argument, runtime, io)?);
                }
                invoke_native(name, &values, *span, runtime, io).map(|_| ())
            } else {
                call_procedure(name, arguments, runtime, io, *span)
            }
        }
        Statement::OpenFile { name, mode, span } => {
            let declared = runtime.environment.declared_type(name, *span)?;
            let path = runtime
                .working_directory
                .join(runtime.environment.file_path(name, *span)?);
            let mode = match mode {
                'W' => FileMode::Write,
                'L' => FileMode::Read,
                'A' => FileMode::Append,
                _ => return Err(Diagnostic::runtime("Invalid file mode", *span)),
            };
            runtime.files.open(name, &path, &declared, mode, *span)
        }
        Statement::CloseFile { name, span } => runtime.files.close(name, *span),
        Statement::WriteFile { name, source, span } => {
            let declared = runtime.environment.declared_type(name, *span)?;
            let value = evaluate(source, runtime, io)?;
            match declared {
                DeclaredType::TextFile => match value {
                    Value::String(text) => runtime.files.text_write(name, &text, *span),
                    _ => Err(Diagnostic::type_error(
                        "Text file write requires a chaine value",
                        *span,
                    )),
                },
                DeclaredType::BinaryFile(record_type) => match value {
                    Value::Struct(value) if value.type_name.eq_ignore_ascii_case(&record_type) => {
                        let declaration = runtime
                            .structs
                            .get(&record_type.to_ascii_lowercase())
                            .ok_or_else(|| {
                                Diagnostic::runtime(
                                    format!("Unknown binary record structure '{}'", record_type),
                                    *span,
                                )
                            })?;
                        let payload = serialize_struct(&value, declaration, *span)?;
                        runtime
                            .files
                            .binary_write_record(name, &record_type, &payload, *span)
                    }
                    Value::Struct(_) => Err(Diagnostic::type_error(
                        "Binary file record type is incompatible",
                        *span,
                    )),
                    _ => Err(Diagnostic::type_error(
                        "Binary file write requires a structure value",
                        *span,
                    )),
                },
                _ => Err(Diagnostic::runtime(
                    format!("Variable '{}' is not a file", name),
                    *span,
                )),
            }
        }
        Statement::ReadFile {
            name,
            destination,
            line,
            span,
        } => {
            let declared = runtime.environment.declared_type(name, *span)?;
            match declared {
                DeclaredType::TextFile => {
                    let text = if *line {
                        runtime.files.text_read_line(name, *span)?
                    } else {
                        runtime.files.text_read_all(name, *span)?
                    };
                    runtime
                        .environment
                        .assign(destination, Value::String(text), *span)
                }
                DeclaredType::BinaryFile(record_type) => {
                    let (record_type_read, payload) =
                        runtime.files.binary_read_record(name, *span)?;
                    if !record_type_read.eq_ignore_ascii_case(&record_type) {
                        return Err(Diagnostic::runtime(
                            format!(
                                "Binary record type '{}' is incompatible with '{}'",
                                record_type_read, record_type
                            ),
                            *span,
                        ));
                    }
                    let declaration = runtime
                        .structs
                        .get(&record_type.to_ascii_lowercase())
                        .ok_or_else(|| {
                            Diagnostic::runtime(
                                format!("Unknown binary record structure '{}'", record_type),
                                *span,
                            )
                        })?;
                    let value = deserialize_struct(&record_type, declaration, &payload, *span)?;
                    runtime.environment.assign(destination, value, *span)
                }
                _ => Err(Diagnostic::runtime(
                    format!("Variable '{}' is not a file", name),
                    *span,
                )),
            }
        }
    }
}

fn execute_block(
    statements: &[Statement],
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
) -> Result<(), Diagnostic> {
    for statement in statements {
        execute_statement(statement, runtime, io)?;
    }
    Ok(())
}

fn require_boolean(value: Value, span: crate::lexer::Span) -> Result<bool, Diagnostic> {
    match value {
        Value::Boolean(value) => Ok(value),
        _ => Err(Diagnostic::type_error(
            "Control-flow condition must evaluate to booleen",
            span,
        )),
    }
}

fn execute_for(
    variable: &str,
    start: &Expression,
    end: &Expression,
    step: Option<&Expression>,
    body: &[Statement],
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
    span: crate::lexer::Span,
) -> Result<(), Diagnostic> {
    if runtime.environment.declared_type(variable, span)?
        != DeclaredType::Simple(crate::types::SimpleType::Integer)
    {
        return Err(Diagnostic::type_error(
            "Pour loop variable must be declared as entier",
            span,
        ));
    }
    let (mut current, end, step) = match (
        evaluate(start, runtime, io)?,
        evaluate(end, runtime, io)?,
        match step {
            Some(step) => evaluate(step, runtime, io)?,
            None => Value::Integer(1),
        },
    ) {
        (Value::Integer(start), Value::Integer(end), Value::Integer(step)) => (start, end, step),
        _ => {
            return Err(Diagnostic::type_error(
                "Pour loop boundaries must evaluate to entier",
                span,
            ));
        }
    };
    if step == 0 {
        return Err(Diagnostic::runtime("Pour step cannot be zero", span));
    }
    while if step > 0 {
        current <= end
    } else {
        current >= end
    } {
        runtime
            .environment
            .assign(variable, Value::Integer(current), span)?;
        execute_block(body, runtime, io)?;
        current = current
            .checked_add(step)
            .ok_or_else(|| Diagnostic::runtime("Pour loop integer overflow", span))?;
    }
    Ok(())
}

fn call_procedure(
    name: &str,
    arguments: &[Expression],
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
    span: crate::lexer::Span,
) -> Result<(), Diagnostic> {
    if runtime.recursion_depth >= MAX_RECURSION_DEPTH {
        return Err(Diagnostic::runtime(
            "Maximum recursion depth exceeded",
            span,
        ));
    }
    let procedure = runtime
        .procedures
        .get(name)
        .cloned()
        .ok_or_else(|| Diagnostic::runtime(format!("Undefined procedure '{}'", name), span))?;
    if procedure.parameters.len() != arguments.len() {
        return Err(Diagnostic::runtime(
            format!(
                "Procedure '{}' expects {} arguments, but {} were provided",
                name,
                procedure.parameters.len(),
                arguments.len()
            ),
            span,
        ));
    }
    let mut argument_values = Vec::new();
    for (parameter, argument) in procedure.parameters.iter().zip(arguments) {
        if parameter.by_reference && !matches!(argument, Expression::Variable { .. }) {
            return Err(Diagnostic::runtime(
                "A var parameter requires a mutable variable argument",
                argument.span(),
            ));
        }
        argument_values.push(evaluate(argument, runtime, io)?);
    }
    runtime.recursion_depth += 1;
    runtime.environment.enter_scope();
    for ((parameter, value), argument) in procedure
        .parameters
        .iter()
        .zip(argument_values)
        .zip(arguments)
    {
        if !declared_value_matches(&parameter.type_name, &value) {
            runtime.environment.leave_scope();
            runtime.recursion_depth -= 1;
            return Err(Diagnostic::type_error(
                format!(
                    "Argument for parameter '{}' has incompatible type",
                    parameter.name
                ),
                span,
            ));
        }
        if parameter.by_reference {
            let Expression::Variable { name: target, .. } = argument else {
                unreachable!()
            };
            runtime.environment.bind_alias(&parameter.name, target);
        } else {
            runtime
                .environment
                .declare(&parameter.name, parameter.type_name.clone());
            runtime.environment.assign(&parameter.name, value, span)?;
        }
    }
    for declaration in &procedure.local_variables {
        for name in &declaration.names {
            runtime.declare_initialized(&name.name, declaration.type_name.clone(), name.span);
        }
    }
    let result = execute_block(&procedure.body, runtime, io);
    runtime.environment.leave_scope();
    runtime.recursion_depth -= 1;
    result
}

fn call_function(
    name: &str,
    arguments: &[Expression],
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
    span: crate::lexer::Span,
) -> Result<Value, Diagnostic> {
    if runtime.recursion_depth >= MAX_RECURSION_DEPTH {
        return Err(Diagnostic::runtime(
            "Maximum recursion depth exceeded",
            span,
        ));
    }
    if runtime.procedures.contains_key(name) {
        return Err(Diagnostic::runtime(
            format!("Procedure '{}' cannot be used as an expression", name),
            span,
        ));
    }
    let function = runtime
        .functions
        .get(name)
        .cloned()
        .ok_or_else(|| Diagnostic::runtime(format!("Undefined function '{}'", name), span))?;
    if function.parameters.len() != arguments.len() {
        return Err(Diagnostic::runtime(
            format!(
                "Function '{}' expects {} arguments, but {} were provided",
                name,
                function.parameters.len(),
                arguments.len()
            ),
            span,
        ));
    }
    let mut argument_values = Vec::new();
    for (parameter, argument) in function.parameters.iter().zip(arguments) {
        if parameter.by_reference && !matches!(argument, Expression::Variable { .. }) {
            return Err(Diagnostic::runtime(
                "A var parameter requires a mutable variable argument",
                argument.span(),
            ));
        }
        argument_values.push(evaluate(argument, runtime, io)?);
    }
    runtime.recursion_depth += 1;
    runtime.environment.enter_scope();
    for ((parameter, value), argument) in function
        .parameters
        .iter()
        .zip(argument_values)
        .zip(arguments)
    {
        if !declared_value_matches(&parameter.type_name, &value) {
            runtime.environment.leave_scope();
            runtime.recursion_depth -= 1;
            return Err(Diagnostic::type_error(
                format!(
                    "Argument for parameter '{}' has incompatible type",
                    parameter.name
                ),
                span,
            ));
        }
        if parameter.by_reference {
            let Expression::Variable { name: target, .. } = argument else {
                unreachable!()
            };
            runtime.environment.bind_alias(&parameter.name, target);
        } else {
            runtime
                .environment
                .declare(&parameter.name, parameter.type_name.clone());
            runtime.environment.assign(&parameter.name, value, span)?;
        }
    }
    for declaration in &function.local_variables {
        for name in &declaration.names {
            runtime.declare_initialized(&name.name, declaration.type_name.clone(), name.span);
        }
    }
    runtime.function_frames.push(FunctionFrame {
        name: function.name.clone(),
        return_type: function.return_type.clone(),
        return_value: None,
    });
    let result = execute_block(&function.body, runtime, io);
    let frame = runtime.function_frames.pop();
    runtime.environment.leave_scope();
    runtime.recursion_depth -= 1;
    result?;
    match frame.and_then(|frame| frame.return_value) {
        Some(value) => Ok(value),
        None => Err(Diagnostic::runtime(
            format!(
                "Function '{}' reached 'Fin' without assigning a return value",
                name
            ),
            span,
        )),
    }
}

fn invoke_native(
    name: &str,
    arguments: &[Value],
    span: crate::lexer::Span,
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
) -> Result<Value, Diagnostic> {
    let function = runtime
        .natives
        .get(name)
        .ok_or_else(|| Diagnostic::runtime(format!("Unknown native function '{}'", name), span))?;
    let working_directory = runtime.working_directory.clone();
    let mut callback =
        |action: NativeCallbackAction<'_>, callback_io: &mut dyn IOHandler| match action {
            NativeCallbackAction::Invoke {
                function,
                arguments,
                span,
            } => call_function_values(function, arguments, span, runtime, callback_io),
            NativeCallbackAction::InvokeProcedure {
                procedure,
                arguments,
                span,
            } => call_procedure_values(procedure, arguments, runtime, callback_io, span)
                .map(|()| Value::Boolean(true)),
            NativeCallbackAction::Validate {
                function,
                parameters,
                return_type,
                span,
            } => {
                validate_callback_signature(function, parameters, return_type, span, runtime)?;
                Ok(Value::Integer(0))
            }
            NativeCallbackAction::ValidateProcedure {
                procedure,
                parameters,
                span,
            } => {
                validate_procedure_callback_signature(procedure, parameters, span, runtime)?;
                Ok(Value::Boolean(true))
            }
        };
    let mut context = NativeContext::new(io, &working_directory, &mut callback);
    function(&mut context, arguments, span)
}

fn validate_procedure_callback_signature(
    name: &str,
    expected: &[DeclaredType],
    span: crate::lexer::Span,
    runtime: &Runtime,
) -> Result<(), Diagnostic> {
    if runtime.functions.contains_key(name) {
        return Err(Diagnostic::runtime(
            format!("Function '{}' cannot be used as a callback procedure", name),
            span,
        ));
    }
    let procedure = runtime.procedures.get(name).ok_or_else(|| {
        Diagnostic::runtime(format!("Undefined callback procedure '{}'", name), span)
    })?;
    if procedure.parameters.len() != expected.len() {
        return Err(Diagnostic::runtime(
            format!(
                "Callback procedure '{}' expects {} parameter(s), but has {}",
                name,
                expected.len(),
                procedure.parameters.len()
            ),
            span,
        ));
    }
    for (parameter, expected) in procedure.parameters.iter().zip(expected) {
        if parameter.by_reference {
            return Err(Diagnostic::runtime(
                format!("Callback procedure '{}' cannot have var parameters", name),
                parameter.span,
            ));
        }
        if &parameter.type_name != expected {
            return Err(Diagnostic::type_error(
                format!(
                    "Callback procedure '{}' parameter '{}' has an incompatible type",
                    name, parameter.name
                ),
                parameter.span,
            ));
        }
    }
    Ok(())
}
fn call_procedure_values(
    name: &str,
    arguments: &[Value],
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
    span: crate::lexer::Span,
) -> Result<(), Diagnostic> {
    if runtime.recursion_depth >= MAX_RECURSION_DEPTH {
        return Err(Diagnostic::runtime(
            "Maximum recursion depth exceeded",
            span,
        ));
    }
    let procedure = runtime.procedures.get(name).cloned().ok_or_else(|| {
        Diagnostic::runtime(format!("Undefined callback procedure '{}'", name), span)
    })?;
    if procedure.parameters.len() != arguments.len() {
        return Err(Diagnostic::runtime(
            format!(
                "Procedure '{}' expects {} arguments, but {} were provided",
                name,
                procedure.parameters.len(),
                arguments.len()
            ),
            span,
        ));
    }
    if procedure.parameters.iter().any(|p| p.by_reference) {
        return Err(Diagnostic::runtime(
            "Native procedure callbacks cannot supply var parameters",
            span,
        ));
    }
    for (parameter, value) in procedure.parameters.iter().zip(arguments) {
        if !declared_value_matches(&parameter.type_name, value) {
            return Err(Diagnostic::type_error(
                format!(
                    "Argument for callback parameter '{}' has incompatible type",
                    parameter.name
                ),
                span,
            ));
        }
    }
    runtime.recursion_depth += 1;
    runtime.environment.enter_scope();
    for (parameter, value) in procedure.parameters.iter().zip(arguments) {
        runtime
            .environment
            .declare(&parameter.name, parameter.type_name.clone());
        runtime
            .environment
            .assign(&parameter.name, value.clone(), span)?;
    }
    for declaration in &procedure.local_variables {
        for name in &declaration.names {
            runtime.declare_initialized(&name.name, declaration.type_name.clone(), name.span);
        }
    }
    let result = execute_block(&procedure.body, runtime, io);
    runtime.environment.leave_scope();
    runtime.recursion_depth -= 1;
    result
}

fn validate_callback_signature(
    name: &str,
    expected_parameters: &[crate::types::DeclaredType],
    expected_return_type: Option<&crate::types::DeclaredType>,
    span: crate::lexer::Span,
    runtime: &Runtime,
) -> Result<(), Diagnostic> {
    if runtime.procedures.contains_key(name) {
        return Err(Diagnostic::runtime(
            format!("Procedure '{}' cannot be used as a callback function", name),
            span,
        ));
    }
    let function = runtime.functions.get(name).ok_or_else(|| {
        Diagnostic::runtime(format!("Undefined callback function '{}'", name), span)
    })?;
    if function.parameters.len() != expected_parameters.len() {
        return Err(Diagnostic::runtime(
            format!(
                "Callback function '{}' expects {} parameter(s), but has {}",
                name,
                expected_parameters.len(),
                function.parameters.len()
            ),
            span,
        ));
    }
    if function
        .parameters
        .iter()
        .any(|parameter| parameter.by_reference)
    {
        return Err(Diagnostic::runtime(
            format!(
                "Callback function '{}' has a var parameter and cannot be called from native code",
                name
            ),
            span,
        ));
    }
    for (parameter, expected) in function.parameters.iter().zip(expected_parameters) {
        if !declared_types_compatible(&parameter.type_name, expected) {
            return Err(Diagnostic::type_error(
                format!(
                    "Callback function '{}' parameter '{}' has incompatible type",
                    name, parameter.name
                ),
                span,
            ));
        }
    }
    if let Some(expected_return) = expected_return_type
        && !declared_types_compatible(&function.return_type, expected_return)
    {
        return Err(Diagnostic::type_error(
            format!("Callback function '{}' has incompatible return type", name),
            span,
        ));
    }
    Ok(())
}

fn declared_types_compatible(
    actual: &crate::types::DeclaredType,
    expected: &crate::types::DeclaredType,
) -> bool {
    use crate::types::DeclaredType;
    match (actual, expected) {
        (DeclaredType::Struct(a), DeclaredType::Struct(b)) => a.eq_ignore_ascii_case(b),
        (DeclaredType::BinaryFile(a), DeclaredType::BinaryFile(b)) => a.eq_ignore_ascii_case(b),
        _ => actual == expected,
    }
}

fn call_function_values(
    name: &str,
    arguments: &[Value],
    span: crate::lexer::Span,
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
) -> Result<Value, Diagnostic> {
    if runtime.recursion_depth >= MAX_RECURSION_DEPTH {
        return Err(Diagnostic::runtime(
            "Maximum recursion depth exceeded",
            span,
        ));
    }
    if runtime.procedures.contains_key(name) {
        return Err(Diagnostic::runtime(
            format!("Procedure '{}' cannot be used as an expression", name),
            span,
        ));
    }
    let function = runtime.functions.get(name).cloned().ok_or_else(|| {
        Diagnostic::runtime(format!("Undefined callback function '{}'", name), span)
    })?;
    if function.parameters.len() != arguments.len() {
        return Err(Diagnostic::runtime(
            format!(
                "Function '{}' expects {} arguments, but {} were provided",
                name,
                function.parameters.len(),
                arguments.len()
            ),
            span,
        ));
    }
    if function
        .parameters
        .iter()
        .any(|parameter| parameter.by_reference)
    {
        return Err(Diagnostic::runtime(
            format!(
                "Callback function '{}' has a var parameter and cannot be called from native code",
                name
            ),
            span,
        ));
    }
    for (parameter, value) in function.parameters.iter().zip(arguments) {
        if !declared_value_matches(&parameter.type_name, value) {
            return Err(Diagnostic::type_error(
                format!(
                    "Argument for parameter '{}' has incompatible type",
                    parameter.name
                ),
                span,
            ));
        }
    }
    runtime.recursion_depth += 1;
    runtime.environment.enter_scope();
    let invocation = (|| {
        for (parameter, value) in function.parameters.iter().zip(arguments.iter().cloned()) {
            runtime
                .environment
                .declare(&parameter.name, parameter.type_name.clone());
            runtime.environment.assign(&parameter.name, value, span)?;
        }
        for declaration in &function.local_variables {
            for name in &declaration.names {
                runtime.declare_initialized(&name.name, declaration.type_name.clone(), name.span);
            }
        }
        runtime.function_frames.push(FunctionFrame {
            name: function.name.clone(),
            return_type: function.return_type.clone(),
            return_value: None,
        });
        let result = execute_block(&function.body, runtime, io);
        let frame = runtime.function_frames.pop();
        result?;
        frame.and_then(|frame| frame.return_value).ok_or_else(|| {
            Diagnostic::runtime(
                format!(
                    "Function '{}' reached 'Fin' without assigning a return value",
                    name
                ),
                span,
            )
        })
    })();
    runtime.environment.leave_scope();
    runtime.recursion_depth -= 1;
    invocation
}

fn deserialize_struct(
    type_name: &str,
    declaration: &crate::ast::StructDeclaration,
    payload: &[u8],
    span: crate::lexer::Span,
) -> Result<Value, Diagnostic> {
    let mut offset = 0usize;
    if payload.len() < 4 {
        return Err(Diagnostic::runtime(
            "Malformed binary structure record",
            span,
        ));
    }
    let field_count_bytes: [u8; 4] = payload[offset..offset + 4]
        .try_into()
        .map_err(|_| Diagnostic::runtime("Malformed binary structure field count", span))?;
    let field_count = u32::from_le_bytes(field_count_bytes) as usize;
    offset += 4;
    if field_count != declaration.fields.len() {
        return Err(Diagnostic::runtime(
            "Malformed binary structure field count",
            span,
        ));
    }
    let mut fields = std::collections::HashMap::new();
    for field in &declaration.fields {
        if offset >= payload.len() {
            return Err(Diagnostic::runtime(
                "Truncated binary structure record",
                span,
            ));
        }
        let tag = payload[offset];
        offset += 1;
        let value = match (tag, &field.type_name) {
            (1, DeclaredType::Simple(crate::types::SimpleType::Integer)) => {
                if payload.len() - offset < 8 {
                    return Err(Diagnostic::runtime("Truncated integer field", span));
                }
                let bytes: [u8; 8] = payload[offset..offset + 8]
                    .try_into()
                    .map_err(|_| Diagnostic::runtime("Malformed integer field", span))?;
                offset += 8;
                Value::Integer(i64::from_le_bytes(bytes))
            }
            (2, DeclaredType::Simple(crate::types::SimpleType::Real)) => {
                if payload.len() - offset < 8 {
                    return Err(Diagnostic::runtime("Truncated real field", span));
                }
                let bytes: [u8; 8] = payload[offset..offset + 8]
                    .try_into()
                    .map_err(|_| Diagnostic::runtime("Malformed real field", span))?;
                offset += 8;
                Value::Real(f64::from_le_bytes(bytes))
            }
            (3, DeclaredType::Simple(crate::types::SimpleType::String)) => {
                if payload.len() - offset < 8 {
                    return Err(Diagnostic::runtime("Truncated string field", span));
                }
                let bytes: [u8; 8] = payload[offset..offset + 8]
                    .try_into()
                    .map_err(|_| Diagnostic::runtime("Malformed string field", span))?;
                offset += 8;
                let length = usize::try_from(u64::from_le_bytes(bytes))
                    .map_err(|_| Diagnostic::runtime("Malformed string length", span))?;
                if payload.len() - offset < length {
                    return Err(Diagnostic::runtime("Truncated string field", span));
                }
                let text = String::from_utf8(payload[offset..offset + length].to_vec())
                    .map_err(|_| Diagnostic::runtime("Malformed UTF-8 string field", span))?;
                offset += length;
                Value::String(text)
            }
            (4, DeclaredType::Simple(crate::types::SimpleType::Boolean)) => {
                if offset >= payload.len() {
                    return Err(Diagnostic::runtime("Truncated boolean field", span));
                }
                let boolean = payload[offset];
                offset += 1;
                if boolean > 1 {
                    return Err(Diagnostic::runtime("Malformed boolean field", span));
                }
                Value::Boolean(boolean == 1)
            }
            (5, DeclaredType::Simple(crate::types::SimpleType::Character)) => {
                if payload.len() - offset < 4 {
                    return Err(Diagnostic::runtime("Truncated character field", span));
                }
                let length_bytes: [u8; 4] = payload[offset..offset + 4]
                    .try_into()
                    .map_err(|_| Diagnostic::runtime("Malformed character length", span))?;
                let bytes: [u32; 1] = [u32::from_le_bytes(length_bytes)];
                offset += 4;
                let length = usize::try_from(bytes[0])
                    .map_err(|_| Diagnostic::runtime("Malformed character length", span))?;
                if payload.len() - offset < length {
                    return Err(Diagnostic::runtime("Truncated character field", span));
                }
                let text = std::str::from_utf8(&payload[offset..offset + length])
                    .map_err(|_| Diagnostic::runtime("Malformed UTF-8 character field", span))?;
                let mut chars = text.chars();
                let character = chars
                    .next()
                    .ok_or_else(|| Diagnostic::runtime("Malformed character field", span))?;
                if chars.next().is_some() {
                    return Err(Diagnostic::runtime("Malformed character field", span));
                }
                offset += length;
                Value::Character(character)
            }
            _ => {
                return Err(Diagnostic::runtime(
                    "Malformed or incompatible binary field",
                    span,
                ));
            }
        };
        fields.insert(field.name.to_ascii_lowercase(), value);
    }
    if offset != payload.len() {
        return Err(Diagnostic::runtime(
            "Malformed trailing binary structure data",
            span,
        ));
    }
    Ok(Value::Struct(crate::interpreter::value::StructValue {
        type_name: type_name.to_string(),
        fields,
    }))
}

fn serialize_struct(
    value: &crate::interpreter::value::StructValue,
    declaration: &crate::ast::StructDeclaration,
    span: crate::lexer::Span,
) -> Result<Vec<u8>, Diagnostic> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&(declaration.fields.len() as u32).to_le_bytes());
    for field in &declaration.fields {
        let field_value = value
            .fields
            .get(&field.name.to_ascii_lowercase())
            .ok_or_else(|| {
                Diagnostic::runtime(
                    format!(
                        "Structure field '{}.{}' has not been initialized",
                        value.type_name, field.name
                    ),
                    span,
                )
            })?;
        match (field.type_name.clone(), field_value) {
            (DeclaredType::Simple(crate::types::SimpleType::Integer), Value::Integer(number)) => {
                payload.push(1);
                payload.extend_from_slice(&number.to_le_bytes());
            }
            (DeclaredType::Simple(crate::types::SimpleType::Real), Value::Real(number)) => {
                payload.push(2);
                payload.extend_from_slice(&number.to_le_bytes());
            }
            (DeclaredType::Simple(crate::types::SimpleType::String), Value::String(text)) => {
                payload.push(3);
                let bytes = text.as_bytes();
                payload.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
                payload.extend_from_slice(bytes);
            }
            (DeclaredType::Simple(crate::types::SimpleType::Boolean), Value::Boolean(boolean)) => {
                payload.push(4);
                payload.push(if *boolean { 1 } else { 0 });
            }
            (
                DeclaredType::Simple(crate::types::SimpleType::Character),
                Value::Character(character),
            ) => {
                payload.push(5);
                let mut utf8 = [0u8; 4];
                let encoded = character.encode_utf8(&mut utf8);
                payload.extend_from_slice(&(encoded.len() as u32).to_le_bytes());
                payload.extend_from_slice(encoded.as_bytes());
            }
            _ => {
                return Err(Diagnostic::type_error(
                    format!(
                        "Cannot serialize incompatible field '{}.{}'",
                        value.type_name, field.name
                    ),
                    span,
                ));
            }
        }
    }
    Ok(payload)
}

fn assign_array_struct_field(
    name: &str,
    indexes: &[Expression],
    field: &str,
    value: Value,
    index_span: crate::lexer::Span,
    span: crate::lexer::Span,
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
) -> Result<(), Diagnostic> {
    let mut evaluated = Vec::new();
    for expression in indexes {
        match evaluate(expression, runtime, io)? {
            Value::Integer(index) => evaluated.push(index),
            _ => {
                return Err(Diagnostic::type_error(
                    "Array indexes must evaluate to entier",
                    index_span,
                ));
            }
        }
    }
    let type_name = match runtime.environment.declared_type(name, index_span)? {
        DeclaredType::Array(array) => match &array.element_type {
            ArrayElementType::Struct(type_name) => type_name.clone(),
            _ => {
                return Err(Diagnostic::type_error(
                    format!("Array '{}' does not contain structures", name),
                    index_span,
                ));
            }
        },
        _ => {
            return Err(Diagnostic::runtime(
                format!("Variable '{}' is not an array", name),
                index_span,
            ));
        }
    };
    let field_type = runtime_field_type(&runtime.structs, &type_name, field, index_span)?;
    let value = coerce_value_for_declared_type(&field_type, value);
    if !declared_value_matches(&field_type, &value) {
        return Err(Diagnostic::type_error(
            format!(
                "Cannot assign incompatible value to field '{}[...].{}'",
                name, field
            ),
            span,
        ));
    }
    runtime
        .environment
        .assign_array_struct_field(name, &evaluated, field, value, span)
}

fn runtime_field_type(
    structs: &HashMap<String, StructDeclaration>,
    type_name: &str,
    path: &str,
    span: crate::lexer::Span,
) -> Result<DeclaredType, Diagnostic> {
    let mut current = type_name.to_string();
    let parts: Vec<_> = path.split('.').collect();
    for (index, part) in parts.iter().enumerate() {
        let decl = structs.get(&current.to_ascii_lowercase()).ok_or_else(|| {
            Diagnostic::runtime(format!("Unknown structure type '{}'", current), span)
        })?;
        let field = decl
            .fields
            .iter()
            .find(|field| field.name.eq_ignore_ascii_case(part))
            .ok_or_else(|| {
                Diagnostic::runtime(
                    format!("Structure '{}' has no field '{}'", current, part),
                    span,
                )
            })?;
        if index + 1 == parts.len() {
            return Ok(field.type_name.clone());
        }
        let DeclaredType::Struct(next) = &field.type_name else {
            return Err(Diagnostic::runtime(
                format!("Field '{}' is not a structure", part),
                span,
            ));
        };
        current = next.clone();
    }
    Err(Diagnostic::runtime("Empty field access path", span))
}

fn evaluate_array_struct_field(
    name: &str,
    indexes: &[Expression],
    field: &str,
    span: crate::lexer::Span,
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
) -> Result<Value, Diagnostic> {
    let mut evaluated = Vec::new();
    for expression in indexes {
        match evaluate(expression, runtime, io)? {
            Value::Integer(index) => evaluated.push(index),
            _ => {
                return Err(Diagnostic::type_error(
                    "Array indexes must evaluate to entier",
                    span,
                ));
            }
        }
    }
    runtime
        .environment
        .get_array_struct_field(name, &evaluated, field, span)
}

fn declared_value_matches(declared: &DeclaredType, value: &Value) -> bool {
    match declared {
        DeclaredType::Simple(simple) => value.matches_simple_type(*simple),
        DeclaredType::Array(array) => match value {
            Value::Array(value) => array.is_assignment_compatible_with(&value.array_type),
            _ => false,
        },
        DeclaredType::Struct(name) => match value {
            Value::Struct(value) => name.eq_ignore_ascii_case(&value.type_name),
            _ => false,
        },
        DeclaredType::TextFile => matches!(value, Value::TextFile(_)),
        DeclaredType::BinaryFile(record) => match value {
            Value::BinaryFile(_) => true,
            Value::Struct(value) => record.eq_ignore_ascii_case(&value.type_name),
            _ => false,
        },
    }
}

fn coerce_value_for_declared_type(declared: &DeclaredType, value: Value) -> Value {
    match declared {
        DeclaredType::Simple(simple) => value.coerce_to_simple_type(*simple),
        DeclaredType::Array(array_type) => match value {
            Value::Array(mut array) => {
                array.rebind_to(array_type);
                Value::Array(array)
            }
            value => value,
        },
        _ => value,
    }
}

fn evaluate(
    expression: &Expression,
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
) -> Result<Value, Diagnostic> {
    match expression {
        Expression::Integer(value) => Ok(Value::Integer(*value)),
        Expression::Real(value) => Ok(Value::Real(*value)),
        Expression::String(value) => Ok(Value::String(value.clone())),
        Expression::Boolean(value) => Ok(Value::Boolean(*value)),
        Expression::Character(value) => Ok(Value::Character(*value)),
        Expression::Variable { name, span } => runtime.environment.get(name, *span),
        Expression::StructField { name, field, span } => {
            runtime.environment.get_struct_field(name, field, *span)
        }
        Expression::ArrayElementField {
            name,
            indexes,
            field,
            span,
        } => evaluate_array_struct_field(name, indexes, field, *span, runtime, io),
        Expression::ArrayAccess {
            name,
            indexes,
            span,
        } => evaluate_array_access(name, indexes, *span, runtime, io),
        Expression::Unary {
            operator,
            operand,
            span,
        } => {
            let value = evaluate(operand, runtime, io)?;
            match (operator, value) {
                (UnaryOperator::Negate, Value::Integer(value)) => {
                    Ok(Value::Integer(value.checked_neg().ok_or_else(|| {
                        Diagnostic::runtime("Integer overflow", *span)
                    })?))
                }
                (UnaryOperator::Negate, Value::Real(value)) => Ok(Value::Real(-value)),
                (UnaryOperator::Not, Value::Boolean(value)) => Ok(Value::Boolean(!value)),
                (_, value) => Err(Diagnostic::type_error(
                    format!("Unary operator cannot be applied to {}", value.type_name()),
                    *span,
                )),
            }
        }

        Expression::Binary {
            left,
            operator,
            right,
            span,
        } => {
            let left = evaluate(left, runtime, io)?;
            let right = evaluate(right, runtime, io)?;
            evaluate_binary(*operator, left, right, *span)
        }
        Expression::Call {
            name,
            arguments,
            span,
        } => {
            if !runtime.functions.contains_key(name)
                && (crate::builtins::is_mutating_procedure(name)
                    || crate::builtins::is_mutating_call(name, arguments.len()))
            {
                return Err(Diagnostic::runtime(
                    format!("Procedure '{}' cannot be used as an expression", name),
                    *span,
                ));
            }
            if crate::builtins::is_builtin(name) && !runtime.functions.contains_key(name) {
                let mut argument_values = Vec::new();
                for argument in arguments {
                    argument_values.push(evaluate(argument, runtime, io)?);
                }
                return crate::builtins::invoke(name, &argument_values, *span).unwrap_or_else(
                    || {
                        Err(Diagnostic::runtime(
                            format!("Unknown built-in function '{}'", name),
                            *span,
                        ))
                    },
                );
            }
            if !runtime.functions.contains_key(name) && runtime.natives.get(name).is_some() {
                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    values.push(evaluate(argument, runtime, io)?);
                }
                return invoke_native(name, &values, *span, runtime, io);
            }
            call_function(name, arguments, runtime, io, *span)
        }
        Expression::EOF { file, span } => {
            let declared = runtime.environment.declared_type(file, *span)?;
            match declared {
                DeclaredType::TextFile => Ok(Value::Boolean(runtime.files.eof_text(file, *span)?)),
                DeclaredType::BinaryFile(_) => match runtime.files.handle(file) {
                    Some(crate::files::FileHandle::Binary(handle))
                        if handle.mode == crate::files::FileMode::Read =>
                    {
                        let reader = handle.reader.as_mut().ok_or_else(|| {
                            Diagnostic::runtime(
                                format!("Binary file '{}' cannot be read", file),
                                *span,
                            )
                        })?;
                        use std::io::Seek;
                        let pos = reader.stream_position().map_err(|error| {
                            Diagnostic::runtime(
                                format!("Cannot inspect binary file '{}': {}", handle.path, error),
                                *span,
                            )
                        })?;
                        let end =
                            reader
                                .get_ref()
                                .seek(std::io::SeekFrom::End(0))
                                .map_err(|error| {
                                    Diagnostic::runtime(
                                        format!(
                                            "Cannot inspect binary file '{}': {}",
                                            handle.path, error
                                        ),
                                        *span,
                                    )
                                })?;
                        reader
                            .seek(std::io::SeekFrom::Start(pos))
                            .map_err(|error| {
                                Diagnostic::runtime(
                                    format!(
                                        "Cannot inspect binary file '{}': {}",
                                        handle.path, error
                                    ),
                                    *span,
                                )
                            })?;
                        Ok(Value::Boolean(pos >= end))
                    }
                    Some(_) => Err(Diagnostic::runtime(
                        format!(
                            "EOF is invalid for binary file '{}' in write or append mode",
                            file
                        ),
                        *span,
                    )),
                    None => Err(Diagnostic::runtime(
                        format!("File '{}' is not open", file),
                        *span,
                    )),
                },
                _ => Err(Diagnostic::runtime(
                    format!("Variable '{}' is not a file", file),
                    *span,
                )),
            }
        }
    }
}

fn evaluate_array_access(
    name: &str,
    indexes: &[Expression],
    span: crate::lexer::Span,
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
) -> Result<Value, Diagnostic> {
    if runtime.environment.declared_type(name, span)? == DeclaredType::Simple(SimpleType::String) {
        if indexes.len() != 1 {
            return Err(Diagnostic::type_error(
                format!("String '{}' requires exactly one character index", name),
                span,
            ));
        }
        let index = match evaluate(&indexes[0], runtime, io)? {
            Value::Integer(index) => index,
            _ => {
                return Err(Diagnostic::type_error(
                    "String index must evaluate to entier",
                    span,
                ));
            }
        };
        if index < 1 {
            return Err(Diagnostic::runtime("String index must be at least 1", span));
        }
        let value = runtime.environment.get(name, span)?;
        let Value::String(value) = value else {
            return Err(Diagnostic::runtime(
                format!("Variable '{}' has invalid string storage", name),
                span,
            ));
        };
        let index = usize::try_from(index - 1)
            .map_err(|_| Diagnostic::runtime("String index is too large", span))?;
        let character = value.chars().nth(index).ok_or_else(|| {
            Diagnostic::runtime(
                format!("String index {} is outside the string", index + 1),
                span,
            )
        })?;
        return Ok(Value::Character(character));
    }

    let mut evaluated = Vec::new();
    for expression in indexes {
        match evaluate(expression, runtime, io)? {
            Value::Integer(index) => evaluated.push(index),
            _ => {
                return Err(Diagnostic::type_error(
                    "Array indexes must evaluate to entier",
                    span,
                ));
            }
        }
    }
    runtime
        .environment
        .get_array_element(name, &evaluated, span)
}

fn execute_mutating_builtin(
    name: &str,
    arguments: &[Expression],
    span: crate::lexer::Span,
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
) -> Result<(), Diagnostic> {
    let normalized = name.to_ascii_lowercase();
    let (expected_count, target_index) = match normalized.as_str() {
        "efface" => (3, 0),
        "insert" => (3, 1),
        "convch" => (2, 1),
        _ => {
            return Err(Diagnostic::runtime(
                format!("Unknown mutating built-in procedure '{}'", name),
                span,
            ));
        }
    };
    if arguments.len() != expected_count {
        return Err(Diagnostic::runtime(
            format!(
                "Built-in '{}' expects {} argument(s), but {} were provided",
                name,
                expected_count,
                arguments.len()
            ),
            span,
        ));
    }

    let mut values = Vec::with_capacity(arguments.len());
    let mut target_name = None;
    for (index, argument) in arguments.iter().enumerate() {
        if index == target_index {
            let Expression::Variable { name: variable, .. } = argument else {
                return Err(Diagnostic::type_error(
                    format!(
                        "Built-in '{}' requires a mutable chaine variable as its destination",
                        name
                    ),
                    span,
                ));
            };
            if runtime.environment.declared_type(variable, span)?
                != DeclaredType::Simple(SimpleType::String)
            {
                return Err(Diagnostic::type_error(
                    format!(
                        "Built-in '{}' destination '{}' must be chaine",
                        name, variable
                    ),
                    span,
                ));
            }
            target_name = Some(variable.clone());
            values.push(runtime.environment.get(variable, span)?);
        } else {
            values.push(evaluate(argument, runtime, io)?);
        }
    }
    let result = crate::builtins::invoke_mutating(name, &values, span).ok_or_else(|| {
        Diagnostic::runtime(
            format!("Unknown mutating built-in procedure '{}'", name),
            span,
        )
    })??;
    let Value::String(value) = result else {
        return Err(Diagnostic::runtime(
            format!("Built-in '{}' returned an invalid mutable value", name),
            span,
        ));
    };
    runtime.environment.assign(
        target_name
            .as_deref()
            .ok_or_else(|| Diagnostic::runtime("Mutable built-in target was not resolved", span))?,
        Value::String(value),
        span,
    )
}

fn evaluate_binary(
    operator: BinaryOperator,
    left: Value,
    right: Value,
    span: crate::lexer::Span,
) -> Result<Value, Diagnostic> {
    use BinaryOperator::*;
    match operator {
        Add => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => {
                Ok(Value::Integer(a.checked_add(b).ok_or_else(|| {
                    Diagnostic::runtime("Integer overflow", span)
                })?))
            }
            (Value::Real(a), Value::Real(b)) => Ok(Value::Real(a + b)),
            (Value::Integer(a), Value::Real(b)) => Ok(Value::Real(a as f64 + b)),
            (Value::Real(a), Value::Integer(b)) => Ok(Value::Real(a + b as f64)),
            (Value::String(a), Value::String(b)) => Ok(Value::String(a + &b)),
            (Value::String(mut text), Value::Character(character)) => {
                text.push(character);
                Ok(Value::String(text))
            }
            (Value::Character(character), Value::String(text)) => {
                let mut result = String::new();
                result.push(character);
                result.push_str(&text);
                Ok(Value::String(result))
            }
            _ => Err(Diagnostic::type_error(
                "The + operator requires compatible numeric or string operands",
                span,
            )),
        },
        Subtract => numeric_binary(operator, left, right, span),
        Multiply => numeric_binary(operator, left, right, span),
        Power => match (left, right) {
            (Value::Integer(base), Value::Integer(exponent)) => {
                let exponent = u32::try_from(exponent).map_err(|_| {
                    Diagnostic::runtime("Integer powers require a non-negative exponent", span)
                })?;
                base.checked_pow(exponent)
                    .map(Value::Integer)
                    .ok_or_else(|| {
                        Diagnostic::runtime("Integer overflow during exponentiation", span)
                    })
            }
            (Value::Integer(base), Value::Real(exponent)) => {
                finite_power(base as f64, exponent, span)
            }
            (Value::Real(base), Value::Integer(exponent)) => {
                finite_power(base, exponent as f64, span)
            }
            (Value::Real(base), Value::Real(exponent)) => finite_power(base, exponent, span),
            _ => Err(Diagnostic::type_error(
                "The ^ operator requires numeric operands",
                span,
            )),
        },
        Divide => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => {
                if b == 0 {
                    Err(Diagnostic::runtime(
                        "Division by zero for operator '/'",
                        span,
                    ))
                } else {
                    a.checked_div(b).map(Value::Integer).ok_or_else(|| {
                        Diagnostic::runtime("Integer overflow for operator '/'", span)
                    })
                }
            }
            (Value::Real(a), Value::Real(b)) => divide_real(a, b, span),
            (Value::Real(a), Value::Integer(b)) => divide_real(a, b as f64, span),
            (Value::Integer(a), Value::Real(b)) => divide_real(a as f64, b, span),
            _ => Err(Diagnostic::type_error(
                "Operator '/' requires numeric operands",
                span,
            )),
        },
        IntegerDivide => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => {
                if b == 0 {
                    Err(Diagnostic::runtime(
                        "Division by zero for operator 'div'",
                        span,
                    ))
                } else {
                    a.checked_div(b).map(Value::Integer).ok_or_else(|| {
                        Diagnostic::runtime("Integer overflow for operator 'div'", span)
                    })
                }
            }
            _ => Err(Diagnostic::type_error(
                "Operator 'div' requires two entier operands",
                span,
            )),
        },
        Modulo | PercentModulo => match (left, right) {
            (Value::Integer(a), Value::Integer(b)) => {
                if b == 0 {
                    Err(Diagnostic::runtime(
                        format!(
                            "Modulo by zero for operator '{}'",
                            if operator == Modulo { "mod" } else { "%" }
                        ),
                        span,
                    ))
                } else {
                    a.checked_rem(b).map(Value::Integer).ok_or_else(|| {
                        Diagnostic::runtime(
                            format!(
                                "Integer overflow for operator '{}'",
                                if operator == Modulo { "mod" } else { "%" }
                            ),
                            span,
                        )
                    })
                }
            }
            _ => Err(Diagnostic::type_error(
                format!(
                    "Operator '{}' requires two entier operands",
                    if operator == Modulo { "mod" } else { "%" }
                ),
                span,
            )),
        },
        Equal => Ok(Value::Boolean(left == right)),
        NotEqual => Ok(Value::Boolean(left != right)),
        Less | Greater | LessEqual | GreaterEqual => compare(left, right, span, operator),
        And => match (left, right) {
            (Value::Boolean(a), Value::Boolean(b)) => Ok(Value::Boolean(a && b)),
            _ => Err(Diagnostic::type_error(
                "et requires two booleen operands",
                span,
            )),
        },
        Or => match (left, right) {
            (Value::Boolean(a), Value::Boolean(b)) => Ok(Value::Boolean(a || b)),
            _ => Err(Diagnostic::type_error(
                "ou requires two booleen operands",
                span,
            )),
        },
    }
}

fn numeric_binary(
    operator: BinaryOperator,
    left: Value,
    right: Value,
    span: crate::lexer::Span,
) -> Result<Value, Diagnostic> {
    if matches!(
        operator,
        BinaryOperator::Subtract | BinaryOperator::Multiply
    ) {
        if let (Value::Integer(a), Value::Integer(b)) = (&left, &right) {
            return match operator {
                BinaryOperator::Subtract => {
                    Ok(Value::Integer(a.checked_sub(*b).ok_or_else(|| {
                        Diagnostic::runtime("Integer overflow", span)
                    })?))
                }
                BinaryOperator::Multiply => {
                    Ok(Value::Integer(a.checked_mul(*b).ok_or_else(|| {
                        Diagnostic::runtime("Integer overflow", span)
                    })?))
                }
                _ => unreachable!(),
            };
        }
    }
    let (a, b) = match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => (a as f64, b as f64),
        (Value::Real(a), Value::Real(b)) => (a, b),
        (Value::Integer(a), Value::Real(b)) => (a as f64, b),
        (Value::Real(a), Value::Integer(b)) => (a, b as f64),
        _ => {
            return Err(Diagnostic::type_error(
                "This arithmetic operator requires numeric operands",
                span,
            ));
        }
    };
    match operator {
        BinaryOperator::Subtract => Ok(Value::Real(a - b)),
        BinaryOperator::Multiply => Ok(Value::Real(a * b)),
        BinaryOperator::Power => finite_power(a, b, span),
        _ => Err(Diagnostic::type_error("Unsupported numeric operator", span)),
    }
}

fn divide_real(left: f64, right: f64, span: crate::lexer::Span) -> Result<Value, Diagnostic> {
    if right == 0.0 {
        return Err(Diagnostic::runtime(
            "Division by zero for operator '/'",
            span,
        ));
    }
    let result = left / right;
    if result.is_finite() {
        Ok(Value::Real(result))
    } else {
        Err(Diagnostic::runtime(
            "Division produced a non-finite result",
            span,
        ))
    }
}

fn finite_power(base: f64, exponent: f64, span: crate::lexer::Span) -> Result<Value, Diagnostic> {
    let result = base.powf(exponent);
    if result.is_finite() {
        Ok(Value::Real(result))
    } else {
        Err(Diagnostic::runtime(
            "Exponentiation produced a non-finite result",
            span,
        ))
    }
}

fn compare(
    left: Value,
    right: Value,
    span: crate::lexer::Span,
    operator: BinaryOperator,
) -> Result<Value, Diagnostic> {
    let result = match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => compare_numbers(a as f64, b as f64, operator),
        (Value::Real(a), Value::Real(b)) => compare_numbers(a, b, operator),
        (Value::Integer(a), Value::Real(b)) => compare_numbers(a as f64, b, operator),
        (Value::Real(a), Value::Integer(b)) => compare_numbers(a, b as f64, operator),
        (Value::String(a), Value::String(b)) => compare_ordering(a.cmp(&b), operator),
        (Value::Character(a), Value::Character(b)) => compare_ordering(a.cmp(&b), operator),
        _ => {
            return Err(Diagnostic::type_error(
                "Comparison requires compatible numeric or string operands",
                span,
            ));
        }
    };
    Ok(Value::Boolean(result))
}

fn compare_numbers(left: f64, right: f64, operator: BinaryOperator) -> bool {
    match operator {
        BinaryOperator::Less => left < right,
        BinaryOperator::Greater => left > right,
        BinaryOperator::LessEqual => left <= right,
        BinaryOperator::GreaterEqual => left >= right,
        _ => false,
    }
}

fn compare_ordering(ordering: std::cmp::Ordering, operator: BinaryOperator) -> bool {
    match operator {
        BinaryOperator::Less => ordering == std::cmp::Ordering::Less,
        BinaryOperator::Greater => ordering == std::cmp::Ordering::Greater,
        BinaryOperator::LessEqual => ordering != std::cmp::Ordering::Greater,
        BinaryOperator::GreaterEqual => ordering != std::cmp::Ordering::Less,
        _ => false,
    }
}

fn input_target_type(
    target: &AssignmentTarget,
    runtime: &Runtime,
    span: crate::lexer::Span,
) -> Result<(String, SimpleType), Diagnostic> {
    let (label, declared) = match target {
        AssignmentTarget::Variable(name) => {
            (name.clone(), runtime.environment.declared_type(name, span)?)
        }
        AssignmentTarget::StructField { name, field, .. } => {
            let DeclaredType::Struct(type_name) = runtime.environment.declared_type(name, span)?
            else {
                return Err(Diagnostic::type_error(
                    format!(
                        "Lire destination '{}.{}' is not a structure field",
                        name, field
                    ),
                    span,
                ));
            };
            (
                format!("{}.{}", name, field),
                runtime_field_type(&runtime.structs, &type_name, field, span)?,
            )
        }
        AssignmentTarget::ArrayElement { name, .. } => {
            let DeclaredType::Array(array) = runtime.environment.declared_type(name, span)? else {
                return Err(Diagnostic::type_error(
                    format!("Lire destination '{}' is not an array element", name),
                    span,
                ));
            };
            (format!("{}[...]", name), array.element_type.declared_type())
        }
        AssignmentTarget::ArrayElementField { name, field, .. } => {
            let DeclaredType::Array(array) = runtime.environment.declared_type(name, span)? else {
                return Err(Diagnostic::type_error(
                    format!(
                        "Lire destination '{}[...].{}' is not an array field",
                        name, field
                    ),
                    span,
                ));
            };
            let ArrayElementType::Struct(type_name) = array.element_type else {
                return Err(Diagnostic::type_error(
                    format!("Array '{}' does not contain structures", name),
                    span,
                ));
            };
            (
                format!("{}[...].{}", name, field),
                runtime_field_type(&runtime.structs, &type_name, field, span)?,
            )
        }
    };
    match declared {
        DeclaredType::Simple(simple) => Ok((label, simple)),
        DeclaredType::Array(_) => Err(Diagnostic::type_error(
            format!(
                "Lire destination '{}' is an array, expected a simple value",
                label
            ),
            span,
        )),
        DeclaredType::Struct(_) => Err(Diagnostic::type_error(
            format!(
                "Lire destination '{}' is a structure, expected a simple value",
                label
            ),
            span,
        )),
        DeclaredType::TextFile | DeclaredType::BinaryFile(_) => Err(Diagnostic::type_error(
            format!(
                "Lire destination '{}' has a file type, expected a simple value",
                label
            ),
            span,
        )),
    }
}

fn evaluate_indexes(
    indexes: &[Expression],
    runtime: &mut Runtime,
    io: &mut dyn IOHandler,
    span: crate::lexer::Span,
) -> Result<Vec<i64>, Diagnostic> {
    indexes
        .iter()
        .map(|expression| match evaluate(expression, runtime, io)? {
            Value::Integer(index) => Ok(index),
            _ => Err(Diagnostic::type_error(
                "Array indexes must evaluate to entier",
                span,
            )),
        })
        .collect()
}

fn parse_input(
    variable: &str,
    declared: crate::types::SimpleType,
    input: &str,
    span: crate::lexer::Span,
) -> Result<Value, Diagnostic> {
    let text = input.trim_end_matches(['\r', '\n']);
    match declared {
        crate::types::SimpleType::Integer => {
            text.trim().parse::<i64>().map(Value::Integer).map_err(|_| {
                Diagnostic::runtime(
                    format!(
                        "Invalid integer input '{}' for variable '{}'",
                        text.trim(),
                        variable
                    ),
                    span,
                )
            })
        }
        crate::types::SimpleType::Real => {
            text.trim().parse::<f64>().map(Value::Real).map_err(|_| {
                Diagnostic::runtime(
                    format!(
                        "Invalid real input '{}' for variable '{}'",
                        text.trim(),
                        variable
                    ),
                    span,
                )
            })
        }
        crate::types::SimpleType::String => Ok(Value::String(text.to_string())),
        crate::types::SimpleType::Boolean => match text.trim().to_ascii_lowercase().as_str() {
            "vrai" | "true" => Ok(Value::Boolean(true)),
            "faux" | "false" => Ok(Value::Boolean(false)),
            _ => Err(Diagnostic::runtime(
                format!(
                    "Invalid boolean input '{}' for destination '{}'; expected booleen (vrai/faux or true/false)",
                    text.trim(),
                    variable
                ),
                span,
            )),
        },
        crate::types::SimpleType::Character => {
            let mut chars = text.trim().chars();
            match (chars.next(), chars.next()) {
                (Some(character), None) => Ok(Value::Character(character)),
                _ => Err(Diagnostic::runtime(
                    format!(
                        "Invalid character input '{}' for destination '{}'; expected exactly one caractere",
                        text.trim(),
                        variable
                    ),
                    span,
                )),
            }
        }
    }
}
