use super::{check_count, require_integer, require_string};
use crate::diagnostics::Diagnostic;
use crate::interpreter::Value;
use crate::lexer::Span;

const MAX_REPEAT_OUTPUT_BYTES: usize = 16 * 1024 * 1024;

pub(super) fn is_builtin(name: &str) -> bool {
    matches!(
        name,
        "trim"
            | "ltrim"
            | "rtrim"
            | "startswith"
            | "endswith"
            | "contains"
            | "replace"
            | "reverse"
            | "repeat"
            | "compchaine"
            | "succ"
            | "pred"
    )
}

pub(super) fn invoke(
    name: &str,
    arguments: &[Value],
    span: Span,
) -> Option<Result<Value, Diagnostic>> {
    match name {
        "trim" | "ltrim" | "rtrim" | "reverse" => Some(
            check_count(name, arguments, 1, span)
                .and_then(|_| unary_string(name, arguments[0].clone(), span)),
        ),
        "succ" | "pred" => Some(
            check_count(name, arguments, 1, span)
                .and_then(|_| adjacent_character(name, &arguments[0], span)),
        ),
        "startswith" | "endswith" | "contains" | "compchaine" => Some(
            check_count(name, arguments, 2, span)
                .and_then(|_| binary_string(name, &arguments[0], &arguments[1], span)),
        ),
        "replace" => Some(
            check_count(name, arguments, 3, span)
                .and_then(|_| replace(&arguments[0], &arguments[1], &arguments[2], span)),
        ),
        "repeat" => Some(
            check_count(name, arguments, 2, span)
                .and_then(|_| repeat(&arguments[0], &arguments[1], span)),
        ),
        _ => None,
    }
}

pub(super) fn invoke_mutating(
    name: &str,
    arguments: &[Value],
    span: Span,
) -> Option<Result<Value, Diagnostic>> {
    match name {
        "efface" => Some(check_count(name, arguments, 3, span).and_then(|_| {
            let value = mutable_string(name, &arguments[0], span)?;
            let position = require_integer(name, &arguments[1], span)?;
            let length = require_integer(name, &arguments[2], span)?;
            erase(value, position, length, span)
        })),
        "insert" => Some(check_count(name, arguments, 3, span).and_then(|_| {
            let inserted = require_string(name, arguments[0].clone(), span)?;
            let destination = mutable_string(name, &arguments[1], span)?;
            let position = require_integer(name, &arguments[2], span)?;
            insert(inserted, destination, position, span)
        })),
        _ => None,
    }
}

fn mutable_string(name: &str, value: &Value, span: Span) -> Result<String, Diagnostic> {
    match value {
        Value::String(value) => Ok(value.clone()),
        _ => Err(Diagnostic::type_error(
            format!("Built-in '{}' requires a mutable chaine variable", name),
            span,
        )),
    }
}

fn erase(mut value: String, position: i64, length: i64, span: Span) -> Result<Value, Diagnostic> {
    if position < 1 {
        return Err(Diagnostic::runtime(
            "efface position is invalid: position must be at least 1",
            span,
        ));
    }
    if length < 0 {
        return Err(Diagnostic::runtime(
            "efface length is invalid: length cannot be negative",
            span,
        ));
    }
    let mut characters: Vec<char> = value.chars().collect();
    let start = usize::try_from(position - 1)
        .map_err(|_| Diagnostic::runtime("efface position cannot be represented", span))?;
    if start > characters.len() {
        return Err(Diagnostic::runtime(
            format!("efface position {} is outside the string", position),
            span,
        ));
    }
    let length = usize::try_from(length)
        .map_err(|_| Diagnostic::runtime("efface length cannot be represented", span))?;
    let end = start.saturating_add(length).min(characters.len());
    characters.drain(start..end);
    value = characters.into_iter().collect();
    Ok(Value::String(value))
}

fn insert(
    inserted: String,
    mut destination: String,
    position: i64,
    span: Span,
) -> Result<Value, Diagnostic> {
    if position < 1 {
        return Err(Diagnostic::runtime(
            "insert position is invalid: position must be at least 1",
            span,
        ));
    }
    let mut characters: Vec<char> = destination.chars().collect();
    let start = usize::try_from(position - 1)
        .map_err(|_| Diagnostic::runtime("insert position cannot be represented", span))?;
    if start > characters.len() {
        return Err(Diagnostic::runtime(
            format!("insert position {} is outside the string", position),
            span,
        ));
    }
    let inserted: Vec<char> = inserted.chars().collect();
    characters.splice(start..start, inserted);
    destination = characters.into_iter().collect();
    Ok(Value::String(destination))
}

fn adjacent_character(name: &str, value: &Value, span: Span) -> Result<Value, Diagnostic> {
    let Value::Character(character) = value else {
        return Err(Diagnostic::type_error(
            format!("Built-in '{}' requires a caractere argument", name),
            span,
        ));
    };
    let code = *character as u32;
    if code > u8::MAX as u32 {
        return Err(Diagnostic::runtime(
            format!("Built-in '{}' requires an ASCII character (0..255)", name),
            span,
        ));
    }
    let next = if name == "succ" {
        code.checked_add(1)
    } else {
        code.checked_sub(1)
    }
    .filter(|value| *value <= u8::MAX as u32)
    .ok_or_else(|| {
        Diagnostic::runtime(
            format!("Built-in '{}' cannot advance beyond the ASCII range", name),
            span,
        )
    })?;
    char::from_u32(next)
        .map(Value::Character)
        .ok_or_else(|| Diagnostic::runtime("Invalid ASCII character code", span))
}

fn unary_string(name: &str, value: Value, span: Span) -> Result<Value, Diagnostic> {
    let value = require_string(name, value, span)?;
    let result = match name {
        "trim" => value.trim().to_string(),
        "ltrim" => value.trim_start().to_string(),
        "rtrim" => value.trim_end().to_string(),
        _ => value.chars().rev().collect(),
    };
    Ok(Value::String(result))
}

fn binary_string(name: &str, left: &Value, right: &Value, span: Span) -> Result<Value, Diagnostic> {
    let left = require_string(name, left.clone(), span)?;
    let right = require_string(name, right.clone(), span)?;
    match name {
        "startswith" => Ok(Value::Boolean(left.starts_with(&right))),
        "endswith" => Ok(Value::Boolean(left.ends_with(&right))),
        "contains" => Ok(Value::Boolean(left.contains(&right))),
        _ => Ok(Value::Integer(match left.cmp(&right) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        })),
    }
}

fn replace(
    source: &Value,
    target: &Value,
    replacement: &Value,
    span: Span,
) -> Result<Value, Diagnostic> {
    let source = require_string("replace", source.clone(), span)?;
    let target = require_string("replace", target.clone(), span)?;
    let replacement = require_string("replace", replacement.clone(), span)?;
    if target.is_empty() {
        return Ok(Value::String(source));
    }
    Ok(Value::String(source.replace(&target, &replacement)))
}

fn repeat(source: &Value, count: &Value, span: Span) -> Result<Value, Diagnostic> {
    let source = require_string("repeat", source.clone(), span)?;
    let count = require_integer("repeat", count, span)?;
    if count < 0 {
        return Err(Diagnostic::runtime("repeat count cannot be negative", span));
    }
    if count == 0 || source.is_empty() {
        return Ok(Value::String(String::new()));
    }
    let count = usize::try_from(count)
        .map_err(|_| Diagnostic::runtime("repeat count is too large", span))?;
    let output_size = source
        .len()
        .checked_mul(count)
        .ok_or_else(|| Diagnostic::runtime("repeat result is too large", span))?;
    if output_size > MAX_REPEAT_OUTPUT_BYTES {
        return Err(Diagnostic::runtime(
            format!(
                "repeat result exceeds the {} byte limit",
                MAX_REPEAT_OUTPUT_BYTES
            ),
            span,
        ));
    }
    let mut result = String::new();
    result
        .try_reserve_exact(output_size)
        .map_err(|_| Diagnostic::runtime("Could not allocate repeat result", span))?;
    for _ in 0..count {
        result.push_str(&source);
    }
    Ok(Value::String(result))
}
