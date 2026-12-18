use super::{check_count, require_integer};
use crate::diagnostics::Diagnostic;
use crate::interpreter::Value;
use crate::lexer::Span;
use rand::Rng;

pub(super) fn is_builtin(name: &str) -> bool {
    name == "alea"
}

pub(super) fn invoke(
    name: &str,
    arguments: &[Value],
    span: Span,
) -> Option<Result<Value, Diagnostic>> {
    if name != "alea" {
        return None;
    }
    Some(check_count(name, arguments, 2, span).and_then(|_| {
        let start = require_integer(name, &arguments[0], span)?;
        let last = require_integer(name, &arguments[1], span)?;
        if start > last {
            return Err(Diagnostic::runtime(
                "alea start must be less than or equal to last",
                span,
            ));
        }
        if start == last {
            return Ok(Value::Integer(start));
        }
        Ok(Value::Integer(rand::rng().random_range(start..=last)))
    }))
}
