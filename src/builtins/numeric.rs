use super::{check_count, require_integer, require_real_or_integer};
use crate::diagnostics::Diagnostic;
use crate::interpreter::Value;
use crate::lexer::Span;

const I64_UPPER_EXCLUSIVE: f64 = 9_223_372_036_854_775_808.0;

pub(super) fn is_builtin(name: &str) -> bool {
    matches!(
        name,
        "min"
            | "max"
            | "plancher"
            | "plafond"
            | "tronc"
            | "frac"
            | "modulo"
            | "signe"
            | "pgcd"
            | "ppcm"
    )
}

pub(super) fn invoke(
    name: &str,
    arguments: &[Value],
    span: Span,
) -> Option<Result<Value, Diagnostic>> {
    match name {
        "min" | "max" | "modulo" => {
            Some(
                check_count(name, arguments, 2, span).and_then(|_| match name {
                    "min" | "max" => min_max(name, &arguments[0], &arguments[1], span),
                    _ => modulo(&arguments[0], &arguments[1], span),
                }),
            )
        }
        "plancher" | "plafond" | "tronc" => Some(
            check_count(name, arguments, 1, span)
                .and_then(|_| round_to_integer(name, &arguments[0], span)),
        ),
        "frac" | "signe" => Some(
            check_count(name, arguments, 1, span)
                .and_then(|_| fractional_or_sign(name, &arguments[0], span)),
        ),
        "pgcd" | "ppcm" => Some(
            check_count(name, arguments, 2, span)
                .and_then(|_| integer_gcd_lcm(name, &arguments[0], &arguments[1], span)),
        ),
        _ => None,
    }
}

fn min_max(name: &str, left: &Value, right: &Value, span: Span) -> Result<Value, Diagnostic> {
    let left_number = numeric_value(name, left, span)?;
    let right_number = numeric_value(name, right, span)?;
    let choose_left = if name == "min" {
        left_number <= right_number
    } else {
        left_number >= right_number
    };
    match (left, right) {
        (Value::Integer(left), Value::Integer(right)) => {
            Ok(Value::Integer(if choose_left { *left } else { *right }))
        }
        (Value::Real(left), Value::Real(right)) => {
            Ok(Value::Real(if choose_left { *left } else { *right }))
        }
        _ => Ok(Value::Real(if choose_left {
            left_number
        } else {
            right_number
        })),
    }
}

fn round_to_integer(name: &str, value: &Value, span: Span) -> Result<Value, Diagnostic> {
    if let Value::Integer(value) = value {
        return Ok(Value::Integer(*value));
    }
    let number = numeric_value(name, value, span)?;
    let rounded = match name {
        "plancher" => number.floor(),
        "plafond" => number.ceil(),
        _ => number.trunc(),
    };
    float_to_integer(name, rounded, span)
}

fn fractional_or_sign(name: &str, value: &Value, span: Span) -> Result<Value, Diagnostic> {
    let number = numeric_value(name, value, span)?;
    match name {
        "frac" => Ok(Value::Real(number - number.trunc())),
        _ => Ok(Value::Integer(if number < 0.0 {
            -1
        } else if number > 0.0 {
            1
        } else {
            0
        })),
    }
}

fn modulo(left: &Value, right: &Value, span: Span) -> Result<Value, Diagnostic> {
    if let (Value::Integer(left), Value::Integer(right)) = (left, right) {
        if *right == 0 {
            return Err(Diagnostic::runtime("modulo division by zero", span));
        }
        return left
            .checked_rem(*right)
            .map(Value::Integer)
            .ok_or_else(|| Diagnostic::runtime("Integer modulo overflow", span));
    }
    let left = numeric_value("modulo", left, span)?;
    let right = numeric_value("modulo", right, span)?;
    if right == 0.0 {
        return Err(Diagnostic::runtime("modulo division by zero", span));
    }
    let result = left % right;
    if !result.is_finite() {
        return Err(Diagnostic::runtime("modulo result is not finite", span));
    }
    Ok(Value::Real(result))
}

fn integer_gcd_lcm(
    name: &str,
    left: &Value,
    right: &Value,
    span: Span,
) -> Result<Value, Diagnostic> {
    let left = require_integer(name, left, span)?;
    let right = require_integer(name, right, span)?;
    let gcd = greatest_common_divisor(left.unsigned_abs(), right.unsigned_abs());
    if name == "pgcd" {
        return i64::try_from(gcd)
            .map(Value::Integer)
            .map_err(|_| Diagnostic::runtime("Greatest common divisor overflows entier", span));
    }
    if left == 0 || right == 0 {
        return Ok(Value::Integer(0));
    }
    let lcm = u128::from(left.unsigned_abs() / gcd) * u128::from(right.unsigned_abs());
    i64::try_from(lcm)
        .map(Value::Integer)
        .map_err(|_| Diagnostic::runtime("Least common multiple overflows entier", span))
}

fn greatest_common_divisor(mut left: u64, mut right: u64) -> u64 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left
}

fn numeric_value(name: &str, value: &Value, span: Span) -> Result<f64, Diagnostic> {
    let (number, _) = require_real_or_integer(name, value, span)?;
    if !number.is_finite() {
        return Err(Diagnostic::runtime(
            format!("Built-in '{}' requires finite numeric arguments", name),
            span,
        ));
    }
    Ok(number)
}

fn float_to_integer(name: &str, value: f64, span: Span) -> Result<Value, Diagnostic> {
    if !value.is_finite() || value < i64::MIN as f64 || value >= I64_UPPER_EXCLUSIVE {
        return Err(Diagnostic::runtime(
            format!("Built-in '{}' result cannot be represented as entier", name),
            span,
        ));
    }
    Ok(Value::Integer(value as i64))
}
