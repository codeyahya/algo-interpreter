use super::{check_count, require_real_or_integer};
use crate::diagnostics::Diagnostic;
use crate::interpreter::Value;
use crate::lexer::Span;

pub(super) fn is_builtin(name: &str) -> bool {
    matches!(
        name,
        "sin"
            | "cos"
            | "tan"
            | "arcsin"
            | "arccos"
            | "arctan"
            | "ln"
            | "log"
            | "exp"
            | "hypot"
            | "pi"
    )
}

pub(super) fn invoke(
    name: &str,
    arguments: &[Value],
    span: Span,
) -> Option<Result<Value, Diagnostic>> {
    match name {
        "pi" => Some(check_count(name, arguments, 0, span).map(|_| Value::Real(PI))),
        "hypot" => Some(check_count(name, arguments, 2, span).and_then(|_| {
            let x = require_finite_numeric(name, &arguments[0], span)?;
            let y = require_finite_numeric(name, &arguments[1], span)?;
            finite_result(name, x.hypot(y), span)
        })),
        "sin" | "cos" | "tan" | "arcsin" | "arccos" | "arctan" | "ln" | "log" | "exp" => {
            Some(check_count(name, arguments, 1, span).and_then(|_| {
                let value = require_finite_numeric(name, &arguments[0], span)?;
                let result = match name {
                    "sin" => value.sin(),
                    "cos" => value.cos(),
                    "tan" => value.tan(),
                    "arcsin" => {
                        if !(-1.0..=1.0).contains(&value) {
                            return Err(Diagnostic::runtime(
                                "arcsin argument must be between -1 and 1",
                                span,
                            ));
                        }
                        value.asin()
                    }
                    "arccos" => {
                        if !(-1.0..=1.0).contains(&value) {
                            return Err(Diagnostic::runtime(
                                "arccos argument must be between -1 and 1",
                                span,
                            ));
                        }
                        value.acos()
                    }
                    "arctan" => value.atan(),
                    "ln" | "log" => {
                        if value <= 0.0 {
                            return Err(Diagnostic::runtime(
                                format!("{} argument must be strictly positive", name),
                                span,
                            ));
                        }
                        if name == "ln" {
                            value.ln()
                        } else {
                            value.log10()
                        }
                    }
                    _ => value.exp(),
                };
                finite_result(name, result, span)
            }))
        }
        _ => None,
    }
}

fn require_finite_numeric(name: &str, value: &Value, span: Span) -> Result<f64, Diagnostic> {
    let (value, _) = require_real_or_integer(name, value, span)?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Diagnostic::runtime(
            format!("Built-in '{}' requires finite numeric arguments", name),
            span,
        ))
    }
}

fn finite_result(name: &str, result: f64, span: Span) -> Result<Value, Diagnostic> {
    if result.is_finite() {
        Ok(Value::Real(result))
    } else {
        Err(Diagnostic::runtime(
            format!("Built-in '{}' produced a non-finite result", name),
            span,
        ))
    }
}

const PI: f64 = std::f64::consts::PI;
