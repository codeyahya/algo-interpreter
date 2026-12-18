use super::{check_count, check_count_range, require_integer};
use crate::diagnostics::Diagnostic;
use crate::interpreter::{ArrayValue, Value};
use crate::lexer::Span;
use crate::types::{ArrayElementType, SimpleType};
use std::cmp::Ordering;

pub(super) fn is_builtin(name: &str) -> bool {
    matches!(
        name,
        "taille"
            | "borneinf"
            | "bornesup"
            | "somme"
            | "moyenne"
            | "minimum"
            | "maximum"
            | "inverser"
            | "trier"
    )
}

pub(super) fn invoke(
    name: &str,
    arguments: &[Value],
    span: Span,
) -> Option<Result<Value, Diagnostic>> {
    match name {
        "taille" => {
            Some(check_count(name, arguments, 1, span).and_then(|_| taille(&arguments[0], span)))
        }
        "borneinf" | "bornesup" => Some(
            check_count_range(name, arguments, 1, 2, span)
                .and_then(|_| borne(name, arguments, span)),
        ),
        "somme" | "moyenne" => Some(
            check_count(name, arguments, 1, span)
                .and_then(|_| aggregate_numeric(name, &arguments[0], span)),
        ),
        "minimum" | "maximum" => Some(
            check_count(name, arguments, 1, span)
                .and_then(|_| array_extreme(name, &arguments[0], span)),
        ),
        "inverser" => Some(
            check_count(name, arguments, 1, span).and_then(|_| reverse_array(&arguments[0], span)),
        ),
        "trier" => Some(
            check_count(name, arguments, 1, span).and_then(|_| sort_array(&arguments[0], span)),
        ),
        _ => None,
    }
}

fn require_array<'a>(
    name: &str,
    value: &'a Value,
    span: Span,
) -> Result<&'a ArrayValue, Diagnostic> {
    match value {
        Value::Array(array) => Ok(array),
        _ => Err(Diagnostic::type_error(
            format!("Built-in '{}' requires a tableau argument", name),
            span,
        )),
    }
}

fn taille(value: &Value, span: Span) -> Result<Value, Diagnostic> {
    let array = require_array("taille", value, span)?;
    let count = i64::try_from(array.elements.len())
        .map_err(|_| Diagnostic::runtime("Array size cannot be represented as entier", span))?;
    Ok(Value::Integer(count))
}

fn borne(name: &str, arguments: &[Value], span: Span) -> Result<Value, Diagnostic> {
    let array = require_array(name, &arguments[0], span)?;
    if array.array_type.dimensions.is_empty() {
        return Err(Diagnostic::runtime(
            format!(
                "Built-in '{}' cannot inspect an array without dimensions",
                name
            ),
            span,
        ));
    }
    let dimension = if arguments.len() == 2 {
        require_integer(name, &arguments[1], span)?
    } else {
        1
    };
    if dimension < 1
        || usize::try_from(dimension)
            .map(|dimension| dimension > array.array_type.dimensions.len())
            .unwrap_or(true)
    {
        return Err(Diagnostic::runtime(
            format!(
                "Dimension for '{}' must be between 1 and {}",
                name,
                array.array_type.dimensions.len()
            ),
            span,
        ));
    }
    let dimension = usize::try_from(dimension - 1)
        .map_err(|_| Diagnostic::runtime("Invalid array dimension", span))?;
    let (lower, upper) = array.array_type.dimensions[dimension];
    Ok(Value::Integer(if name == "borneinf" {
        lower
    } else {
        upper
    }))
}

fn aggregate_numeric(name: &str, value: &Value, span: Span) -> Result<Value, Diagnostic> {
    let array = require_array(name, value, span)?;
    let count = array.elements.len();
    if name == "moyenne" && count == 0 {
        return Err(Diagnostic::runtime(
            "moyenne cannot be calculated for an empty array",
            span,
        ));
    }
    match &array.array_type.element_type {
        ArrayElementType::Simple(SimpleType::Integer) if name == "somme" => {
            let mut sum = 0i64;
            for element in &array.elements {
                let element = initialized_element(name, element.as_ref(), span)?;
                let Value::Integer(value) = element else {
                    return Err(incompatible_element(name, span));
                };
                sum = sum
                    .checked_add(*value)
                    .ok_or_else(|| Diagnostic::runtime("somme integer overflow", span))?;
            }
            Ok(Value::Integer(sum))
        }
        ArrayElementType::Simple(SimpleType::Integer)
        | ArrayElementType::Simple(SimpleType::Real) => {
            let mut sum = 0.0f64;
            for element in &array.elements {
                let element = initialized_element(name, element.as_ref(), span)?;
                let value = match element {
                    Value::Integer(value) => *value as f64,
                    Value::Real(value) if value.is_finite() => *value,
                    Value::Real(_) => {
                        return Err(Diagnostic::runtime(
                            format!("Built-in '{}' requires finite array values", name),
                            span,
                        ));
                    }
                    _ => return Err(incompatible_element(name, span)),
                };
                sum += value;
                if !sum.is_finite() {
                    return Err(Diagnostic::runtime(
                        format!("Built-in '{}' result is not finite", name),
                        span,
                    ));
                }
            }
            if name == "moyenne" {
                Ok(Value::Real(sum / count as f64))
            } else {
                Ok(Value::Real(sum))
            }
        }
        _ => Err(Diagnostic::type_error(
            format!("Built-in '{}' requires a numeric array", name),
            span,
        )),
    }
}

fn array_extreme(name: &str, value: &Value, span: Span) -> Result<Value, Diagnostic> {
    let array = require_array(name, value, span)?;
    if array.elements.is_empty() {
        return Err(Diagnostic::runtime(
            format!("{} cannot be calculated for an empty array", name),
            span,
        ));
    }
    if !matches!(&array.array_type.element_type, ArrayElementType::Simple(_)) {
        return Err(Diagnostic::type_error(
            format!("Built-in '{}' does not support structure arrays", name),
            span,
        ));
    }
    let mut best = initialized_element(name, array.elements[0].as_ref(), span)?.clone();
    for element in array.elements.iter().skip(1) {
        let element = initialized_element(name, element.as_ref(), span)?;
        let ordering = compare_primitive(&best, element, name, span)?;
        if (name == "minimum" && ordering == Ordering::Greater)
            || (name == "maximum" && ordering == Ordering::Less)
        {
            best = element.clone();
        }
    }
    Ok(best)
}

fn reverse_array(value: &Value, span: Span) -> Result<Value, Diagnostic> {
    let mut array = require_array("inverser", value, span)?.clone();
    array.elements.reverse();
    Ok(Value::Array(array))
}

fn sort_array(value: &Value, span: Span) -> Result<Value, Diagnostic> {
    let mut array = require_array("trier", value, span)?.clone();
    let sorted: Vec<Value> = match &array.array_type.element_type {
        ArrayElementType::Simple(SimpleType::Integer) => {
            sort_values(&array, "trier", span, |value| match value {
                Value::Integer(value) => Some(*value),
                _ => None,
            })?
            .into_iter()
            .map(Value::Integer)
            .collect()
        }
        ArrayElementType::Simple(SimpleType::Real) => {
            let mut values = Vec::with_capacity(array.elements.len());
            for element in &array.elements {
                match initialized_element("trier", element.as_ref(), span)? {
                    Value::Real(value) if value.is_finite() => values.push(*value),
                    Value::Real(_) => {
                        return Err(Diagnostic::runtime(
                            "trier requires finite real values",
                            span,
                        ));
                    }
                    _ => return Err(incompatible_element("trier", span)),
                }
            }
            values.sort_by(f64::total_cmp);
            values.into_iter().map(Value::Real).collect()
        }
        ArrayElementType::Simple(SimpleType::String) => {
            sort_values(&array, "trier", span, |value| match value {
                Value::String(value) => Some(value.clone()),
                _ => None,
            })?
            .into_iter()
            .map(Value::String)
            .collect()
        }
        ArrayElementType::Simple(SimpleType::Boolean) => {
            sort_values(&array, "trier", span, |value| match value {
                Value::Boolean(value) => Some(*value),
                _ => None,
            })?
            .into_iter()
            .map(Value::Boolean)
            .collect()
        }
        ArrayElementType::Simple(SimpleType::Character) => {
            sort_values(&array, "trier", span, |value| match value {
                Value::Character(value) => Some(*value),
                _ => None,
            })?
            .into_iter()
            .map(Value::Character)
            .collect()
        }
        ArrayElementType::Struct(_) => {
            return Err(Diagnostic::type_error(
                "Built-in 'trier' does not support structure arrays",
                span,
            ));
        }
    };
    array.elements = sorted.into_iter().map(Some).collect();
    Ok(Value::Array(array))
}

fn sort_values<T: Ord>(
    array: &ArrayValue,
    name: &str,
    span: Span,
    extract: impl Fn(&Value) -> Option<T>,
) -> Result<Vec<T>, Diagnostic> {
    let mut values = Vec::with_capacity(array.elements.len());
    for element in &array.elements {
        let element = initialized_element(name, element.as_ref(), span)?;
        let value = extract(element).ok_or_else(|| incompatible_element(name, span))?;
        values.push(value);
    }
    values.sort();
    Ok(values)
}

fn compare_primitive(
    left: &Value,
    right: &Value,
    name: &str,
    span: Span,
) -> Result<Ordering, Diagnostic> {
    match (left, right) {
        (Value::Integer(left), Value::Integer(right)) => Ok(left.cmp(right)),
        (Value::Real(left), Value::Real(right)) if left.is_finite() && right.is_finite() => left
            .partial_cmp(right)
            .ok_or_else(|| incompatible_element(name, span)),
        (Value::String(left), Value::String(right)) => Ok(left.cmp(right)),
        (Value::Boolean(left), Value::Boolean(right)) => Ok(left.cmp(right)),
        (Value::Character(left), Value::Character(right)) => Ok(left.cmp(right)),
        (Value::Real(_), Value::Real(_)) => Err(Diagnostic::runtime(
            format!("Built-in '{}' requires finite real values", name),
            span,
        )),
        _ => Err(incompatible_element(name, span)),
    }
}

fn initialized_element<'a>(
    name: &str,
    value: Option<&'a Value>,
    span: Span,
) -> Result<&'a Value, Diagnostic> {
    value.ok_or_else(|| {
        Diagnostic::runtime(
            format!(
                "Built-in '{}' encountered an uninitialized array element",
                name
            ),
            span,
        )
    })
}

fn incompatible_element(name: &str, span: Span) -> Diagnostic {
    Diagnostic::type_error(
        format!(
            "Built-in '{}' encountered an incompatible array element",
            name
        ),
        span,
    )
}
