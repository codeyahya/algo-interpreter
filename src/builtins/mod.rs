use crate::diagnostics::Diagnostic;
use crate::interpreter::Value;
use crate::lexer::Span;

mod arrays;
mod math;
mod numeric;
mod random;
mod strings;

pub fn is_builtin(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    matches!(
        name.as_str(),
        "long"
            | "copy"
            | "position"
            | "majus"
            | "minus"
            | "asc"
            | "ascii"
            | "car"
            | "efface"
            | "insert"
            | "abs"
            | "racine"
            | "arrondi"
            | "entier"
            | "convch"
    ) || numeric::is_builtin(&name)
        || math::is_builtin(&name)
        || random::is_builtin(&name)
        || arrays::is_builtin(&name)
        || strings::is_builtin(&name)
}

pub fn is_mutating_procedure(name: &str) -> bool {
    matches!(name.to_ascii_lowercase().as_str(), "efface" | "insert")
}

pub fn is_mutating_call(name: &str, argument_count: usize) -> bool {
    is_mutating_procedure(name) || (name.eq_ignore_ascii_case("convch") && argument_count == 2)
}

pub fn invoke(name: &str, arguments: &[Value], span: Span) -> Option<Result<Value, Diagnostic>> {
    let normalized = name.to_ascii_lowercase();
    if let Some(result) = numeric::invoke(&normalized, arguments, span) {
        return Some(result);
    }
    if let Some(result) = math::invoke(&normalized, arguments, span) {
        return Some(result);
    }
    if let Some(result) = random::invoke(&normalized, arguments, span) {
        return Some(result);
    }
    if let Some(result) = arrays::invoke(&normalized, arguments, span) {
        return Some(result);
    }
    if let Some(result) = strings::invoke(&normalized, arguments, span) {
        return Some(result);
    }
    match normalized.as_str() {
        "long" => Some(
            check_count(name, arguments, 1, span).and_then(|_| long(arguments[0].clone(), span)),
        ),
        "copy" => Some(check_count(name, arguments, 3, span).and_then(|_| copy(&arguments, span))),
        "position" => {
            Some(check_count(name, arguments, 2, span).and_then(|_| position(&arguments, span)))
        }
        "majus" => Some(
            check_count(name, arguments, 1, span).and_then(|_| majus(arguments[0].clone(), span)),
        ),
        "minus" => Some(
            check_count(name, arguments, 1, span).and_then(|_| minus(arguments[0].clone(), span)),
        ),
        "ascii" | "asc" => Some(
            check_count(name, arguments, 1, span).and_then(|_| ascii(arguments[0].clone(), span)),
        ),
        "car" => Some(
            check_count(name, arguments, 1, span).and_then(|_| car(arguments[0].clone(), span)),
        ),
        "abs" => Some(
            check_count(name, arguments, 1, span)
                .and_then(|_| abs_value(arguments[0].clone(), span)),
        ),
        "racine" => Some(
            check_count(name, arguments, 1, span).and_then(|_| racine(arguments[0].clone(), span)),
        ),
        "arrondi" => Some(
            check_count(name, arguments, 1, span).and_then(|_| arrondi(arguments[0].clone(), span)),
        ),
        "entier" => Some(
            check_count(name, arguments, 1, span).and_then(|_| entier(arguments[0].clone(), span)),
        ),
        "convch" => Some(
            check_count(name, arguments, 1, span).and_then(|_| convch(arguments[0].clone(), span)),
        ),
        _ => None,
    }
}

pub fn invoke_mutating(
    name: &str,
    arguments: &[Value],
    span: Span,
) -> Option<Result<Value, Diagnostic>> {
    let normalized = name.to_ascii_lowercase();
    if normalized == "convch" {
        return Some(check_count(name, arguments, 2, span).and_then(|_| {
            if !matches!(arguments[1], Value::String(_)) {
                return Err(Diagnostic::type_error(
                    "Built-in 'convch' requires a mutable chaine variable as its second argument",
                    span,
                ));
            }
            convch(arguments[0].clone(), span)
        }));
    }
    strings::invoke_mutating(&normalized, arguments, span)
}

pub(super) fn check_count(
    name: &str,
    arguments: &[Value],
    expected: usize,
    span: Span,
) -> Result<(), Diagnostic> {
    if arguments.len() == expected {
        Ok(())
    } else {
        Err(Diagnostic::runtime(
            format!(
                "Built-in '{}' expects {} argument(s), but {} were provided",
                name,
                expected,
                arguments.len()
            ),
            span,
        ))
    }
}

pub(super) fn check_count_range(
    name: &str,
    arguments: &[Value],
    minimum: usize,
    maximum: usize,
    span: Span,
) -> Result<(), Diagnostic> {
    if (minimum..=maximum).contains(&arguments.len()) {
        Ok(())
    } else {
        Err(Diagnostic::runtime(
            format!(
                "Built-in '{}' expects between {} and {} argument(s), but {} were provided",
                name,
                minimum,
                maximum,
                arguments.len()
            ),
            span,
        ))
    }
}

pub(super) fn require_string(name: &str, value: Value, span: Span) -> Result<String, Diagnostic> {
    match value {
        Value::String(value) => Ok(value),
        Value::Character(value) => Ok(value.to_string()),
        _ => Err(Diagnostic::type_error(
            format!("Built-in '{}' requires a chaine argument", name),
            span,
        )),
    }
}

fn convch(value: Value, span: Span) -> Result<Value, Diagnostic> {
    let text = match value {
        Value::Integer(value) => value.to_string(),
        Value::Real(value) => value.to_string(),
        Value::Boolean(value) => {
            if value {
                "vrai".to_string()
            } else {
                "faux".to_string()
            }
        }
        _ => {
            return Err(Diagnostic::type_error(
                "Built-in 'convch' requires an entier, reel, or booleen argument",
                span,
            ));
        }
    };
    Ok(Value::String(text))
}

pub(super) fn require_integer(name: &str, value: &Value, span: Span) -> Result<i64, Diagnostic> {
    match value {
        Value::Integer(value) => Ok(*value),
        _ => Err(Diagnostic::type_error(
            format!("Built-in '{}' requires entier argument(s)", name),
            span,
        )),
    }
}

pub(super) fn require_real_or_integer(
    name: &str,
    value: &Value,
    span: Span,
) -> Result<(f64, bool), Diagnostic> {
    match value {
        Value::Integer(value) => Ok((*value as f64, true)),
        Value::Real(value) => Ok((*value, false)),
        _ => Err(Diagnostic::type_error(
            format!("Built-in '{}' requires a numeric argument", name),
            span,
        )),
    }
}

fn long(value: Value, span: Span) -> Result<Value, Diagnostic> {
    let value = require_string("long", value, span)?;
    let length = i64::try_from(value.chars().count())
        .map_err(|_| Diagnostic::runtime("String length cannot be represented as entier", span))?;
    Ok(Value::Integer(length))
}

fn copy(arguments: &[Value], span: Span) -> Result<Value, Diagnostic> {
    let value = require_string("copy", arguments[0].clone(), span)?;
    let position = require_integer("copy", &arguments[1], span)?;
    let length = require_integer("copy", &arguments[2], span)?;
    if position < 1 {
        return Err(Diagnostic::runtime(
            "copy position is invalid: position must be at least 1",
            span,
        ));
    }
    if length < 0 {
        return Err(Diagnostic::runtime(
            "copy length is invalid: length cannot be negative",
            span,
        ));
    }
    let characters: Vec<char> = value.chars().collect();
    let start = usize::try_from(position - 1)
        .map_err(|_| Diagnostic::runtime("copy position cannot be represented", span))?;
    let length = usize::try_from(length)
        .map_err(|_| Diagnostic::runtime("copy length cannot be represented", span))?;
    if start > characters.len() {
        return Err(Diagnostic::runtime(
            format!("copy position {} is outside the string", position),
            span,
        ));
    }
    let end = start.saturating_add(length).min(characters.len());
    Ok(Value::String(characters[start..end].iter().collect()))
}

fn position(arguments: &[Value], span: Span) -> Result<Value, Diagnostic> {
    let needle = require_string("position", arguments[0].clone(), span)?;
    let haystack = require_string("position", arguments[1].clone(), span)?;
    if needle.is_empty() {
        return Ok(Value::Integer(1));
    }
    let haystack_chars: Vec<char> = haystack.chars().collect();
    let needle_chars: Vec<char> = needle.chars().collect();
    if needle_chars.len() > haystack_chars.len() {
        return Ok(Value::Integer(0));
    }
    for start in 0..=haystack_chars.len() - needle_chars.len() {
        if haystack_chars[start..start + needle_chars.len()] == needle_chars {
            return Ok(Value::Integer(i64::try_from(start + 1).unwrap_or(i64::MAX)));
        }
    }
    Ok(Value::Integer(0))
}

fn majus(value: Value, span: Span) -> Result<Value, Diagnostic> {
    match value {
        Value::Character(character) => {
            let mut uppercase = character.to_uppercase();
            let first = uppercase
                .next()
                .ok_or_else(|| Diagnostic::runtime("majus could not uppercase character", span))?;
            if uppercase.next().is_some() {
                return Err(Diagnostic::runtime(
                    "majus cannot convert this character to a single caractere",
                    span,
                ));
            }
            Ok(Value::Character(first))
        }
        value => {
            let value = require_string("majus", value, span)?;
            Ok(Value::String(value.to_uppercase()))
        }
    }
}

fn minus(value: Value, span: Span) -> Result<Value, Diagnostic> {
    let value = require_string("minus", value, span)?;
    Ok(Value::String(value.to_lowercase()))
}

fn ascii(value: Value, span: Span) -> Result<Value, Diagnostic> {
    let character = match value {
        Value::Character(character) => character,
        Value::String(value) => {
            let mut characters = value.chars();
            let Some(character) = characters.next() else {
                return Err(Diagnostic::type_error(
                    "Built-in 'ascii' requires a string containing exactly one character",
                    span,
                ));
            };
            if characters.next().is_some() {
                return Err(Diagnostic::type_error(
                    "Built-in 'ascii' requires a string containing exactly one character",
                    span,
                ));
            }
            character
        }
        _ => {
            return Err(Diagnostic::type_error(
                "Built-in 'ascii' requires a chaine or caractere argument",
                span,
            ));
        }
    };
    if character as u32 > u8::MAX as u32 {
        return Err(Diagnostic::runtime(
            "Built-in 'ascii' requires an ASCII character (0..255)",
            span,
        ));
    }
    Ok(Value::Integer(character as i64))
}

fn car(value: Value, span: Span) -> Result<Value, Diagnostic> {
    let code = require_integer("car", &value, span)?;
    let code = u32::try_from(code)
        .ok()
        .filter(|code| *code <= u8::MAX as u32)
        .ok_or_else(|| {
            Diagnostic::runtime(
                format!("Invalid ASCII character code {} for car()", code),
                span,
            )
        })?;
    let character = char::from_u32(code).ok_or_else(|| {
        Diagnostic::runtime(
            format!("Invalid ASCII character code {} for car()", code),
            span,
        )
    })?;
    Ok(Value::Character(character))
}

fn abs_value(value: Value, span: Span) -> Result<Value, Diagnostic> {
    match value {
        Value::Integer(value) => value
            .checked_abs()
            .map(Value::Integer)
            .ok_or_else(|| Diagnostic::runtime("Integer absolute value overflow", span)),
        Value::Real(value) => Ok(Value::Real(value.abs())),
        _ => Err(Diagnostic::type_error(
            "Built-in 'abs' requires a numeric argument",
            span,
        )),
    }
}

fn racine(value: Value, span: Span) -> Result<Value, Diagnostic> {
    let (value, _) = require_real_or_integer("racine", &value, span)?;
    if value < 0.0 {
        return Err(Diagnostic::runtime(
            "Square root requires a non-negative argument",
            span,
        ));
    }
    if !value.is_finite() {
        return Err(Diagnostic::runtime(
            "Square root input must be finite",
            span,
        ));
    }
    Ok(Value::Real(value.sqrt()))
}

fn arrondi(value: Value, span: Span) -> Result<Value, Diagnostic> {
    let value = match value {
        Value::Integer(value) => return Ok(Value::Integer(value)),
        Value::Real(value) => value,
        _ => {
            return Err(Diagnostic::type_error(
                "Built-in 'arrondi' requires a numeric argument",
                span,
            ));
        }
    };
    if !value.is_finite() {
        return Err(Diagnostic::runtime("arrondi requires a finite value", span));
    }
    let rounded = value.round();
    let integer = i64::try_from(rounded as i128)
        .map_err(|_| Diagnostic::runtime("Rounded value cannot be represented as entier", span))?;
    Ok(Value::Integer(integer))
}

fn entier(value: Value, span: Span) -> Result<Value, Diagnostic> {
    let value = match value {
        Value::Integer(value) => return Ok(Value::Integer(value)),
        Value::Real(value) => value,
        _ => {
            return Err(Diagnostic::type_error(
                "Built-in 'entier' requires a numeric argument",
                span,
            ));
        }
    };
    if !value.is_finite() {
        return Err(Diagnostic::runtime("entier requires a finite value", span));
    }
    let truncated = value.trunc();
    i64::try_from(truncated as i128)
        .map(Value::Integer)
        .map_err(|_| Diagnostic::runtime("Converted value cannot be represented as entier", span))
}
