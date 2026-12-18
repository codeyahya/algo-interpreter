use super::Value;
use crate::diagnostics::Diagnostic;
use crate::lexer::Span;
use crate::types::{ArrayElementType, DeclaredType, SimpleType};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct Variable {
    pub value: Value,
    pub declared_type: DeclaredType,
}

fn array_element_matches(element_type: &ArrayElementType, value: &Value) -> bool {
    match (element_type, value) {
        (ArrayElementType::Simple(simple), value) => value.matches_simple_type(*simple),
        (ArrayElementType::Struct(expected), Value::Struct(actual)) => {
            expected.eq_ignore_ascii_case(&actual.type_name)
        }
        _ => false,
    }
}

#[derive(Debug)]
pub struct Environment {
    scopes: Vec<HashMap<String, Variable>>,
    aliases: Vec<HashMap<String, String>>,
    constants: HashSet<String>,
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            aliases: vec![HashMap::new()],
            constants: HashSet::new(),
        }
    }
}

impl Environment {
    pub fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
        self.aliases.push(HashMap::new());
    }

    pub fn leave_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
            self.aliases.pop();
        }
    }

    pub fn bind_alias(&mut self, parameter: &str, target: &str) {
        if let Some(scope) = self.aliases.last_mut() {
            scope.insert(parameter.to_string(), target.to_string());
        }
    }

    fn resolve_name(&self, name: &str) -> String {
        let mut result = name.to_string();
        for _ in 0..self.aliases.len() {
            let next = self
                .aliases
                .iter()
                .rev()
                .find_map(|scope| scope.get(&result))
                .cloned();
            match next {
                Some(name) if name != result => result = name,
                _ => break,
            }
        }
        result
    }

    pub fn declare(&mut self, name: &str, declared_type: DeclaredType) {
        let value = match &declared_type {
            DeclaredType::Simple(SimpleType::Integer) => Value::Integer(0),
            DeclaredType::Simple(SimpleType::Real) => Value::Real(0.0),
            DeclaredType::Simple(SimpleType::String) => Value::String(String::new()),
            DeclaredType::Simple(SimpleType::Boolean) => Value::Boolean(false),
            DeclaredType::Simple(SimpleType::Character) => Value::Character('\0'),
            DeclaredType::Array(array_type) => {
                Value::Array(super::value::ArrayValue::new(array_type.clone()))
            }
            DeclaredType::Struct(name) => Value::Struct(super::value::StructValue {
                type_name: name.clone(),
                fields: HashMap::new(),
            }),
            DeclaredType::TextFile => Value::TextFile(format!("{}.txt", name)),
            DeclaredType::BinaryFile(_) => Value::BinaryFile(format!("{}.bin", name)),
        };
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(
                name.to_string(),
                Variable {
                    value,
                    declared_type,
                },
            );
        }
    }

    pub fn declare_constant(&mut self, name: &str, value: Value, declared_type: DeclaredType) {
        self.scopes[0].insert(
            name.to_string(),
            Variable {
                value,
                declared_type,
            },
        );
        self.constants.insert(name.to_string());
    }

    fn ensure_mutable(&self, name: &str, span: Span) -> Result<(), Diagnostic> {
        let resolved = self.resolve_name(name);
        let is_constant_binding = self
            .scopes
            .iter()
            .rev()
            .enumerate()
            .find_map(|(depth, scope)| {
                scope
                    .contains_key(&resolved)
                    .then_some(depth == self.scopes.len() - 1 && self.constants.contains(&resolved))
            })
            .unwrap_or(false);
        if is_constant_binding {
            Err(Diagnostic::runtime(
                format!("Cannot modify constant '{}'", name),
                span,
            ))
        } else {
            Ok(())
        }
    }

    pub fn get(&self, name: &str, span: Span) -> Result<Value, Diagnostic> {
        let name = self.resolve_name(name);
        for scope in self.scopes.iter().rev() {
            if let Some(variable) = scope.get(&name) {
                return Ok(variable.value.clone());
            }
        }
        Err(Diagnostic::runtime(
            format!("Unknown variable '{}'", name),
            span,
        ))
    }

    pub fn get_array_struct_field(
        &self,
        name: &str,
        indexes: &[i64],
        field: &str,
        span: Span,
    ) -> Result<Value, Diagnostic> {
        let value = self.get_array_element(name, indexes, span)?;
        let Value::Struct(struct_value) = value else {
            return Err(Diagnostic::runtime(
                format!("Array element '{}[...]' is not a structure", name),
                span,
            ));
        };
        let mut current = Value::Struct(struct_value);
        for part in field.split('.') {
            let Value::Struct(s) = current else {
                return Err(Diagnostic::runtime(
                    format!("Cannot access field '{}' on non-structure", part),
                    span,
                ));
            };
            current = s
                .fields
                .get(&part.to_ascii_lowercase())
                .cloned()
                .ok_or_else(|| {
                    Diagnostic::runtime(format!("Unknown field '{}[...].{}'", name, part), span)
                })?;
        }
        Ok(current)
    }

    pub fn assign_array_struct_field(
        &mut self,
        name: &str,
        indexes: &[i64],
        field: &str,
        value: Value,
        span: Span,
    ) -> Result<(), Diagnostic> {
        self.ensure_mutable(name, span)?;
        for scope in self.scopes.iter_mut().rev() {
            if let Some(variable) = scope.get_mut(name) {
                let DeclaredType::Array(array_type) = &variable.declared_type else {
                    return Err(Diagnostic::runtime(
                        format!("Variable '{}' is not an array", name),
                        span,
                    ));
                };
                if indexes.len() != array_type.dimensions.len() {
                    return Err(Diagnostic::runtime(
                        format!(
                            "Array '{}' requires {} indexes, but {} were provided",
                            name,
                            array_type.dimensions.len(),
                            indexes.len()
                        ),
                        span,
                    ));
                }
                for (index, (lower, upper)) in indexes.iter().zip(array_type.dimensions.iter()) {
                    if index < lower || index > upper {
                        return Err(Diagnostic::runtime(
                            format!(
                                "Array index {} is outside bounds {}..{} for array '{}'",
                                index, lower, upper, name
                            ),
                            span,
                        ));
                    }
                }
                let Value::Array(array) = &mut variable.value else {
                    return Err(Diagnostic::runtime(
                        format!("Variable '{}' has invalid array storage", name),
                        span,
                    ));
                };
                let flat = array
                    .flat_index(indexes)
                    .ok_or_else(|| Diagnostic::runtime("Invalid array index", span))?;
                let Some(Some(Value::Struct(struct_value))) = array.elements.get_mut(flat) else {
                    return Err(Diagnostic::runtime(
                        format!(
                            "Array element '{}[...]' is not an initialized structure",
                            name
                        ),
                        span,
                    ));
                };
                let parts: Vec<_> = field.split('.').collect();
                let mut current = struct_value;
                for part in &parts[..parts.len() - 1] {
                    let Some(Value::Struct(next)) =
                        current.fields.get_mut(&part.to_ascii_lowercase())
                    else {
                        return Err(Diagnostic::runtime(
                            format!("Cannot access nested field '{}'", part),
                            span,
                        ));
                    };
                    current = next;
                }
                current
                    .fields
                    .insert(parts[parts.len() - 1].to_ascii_lowercase(), value);
                return Ok(());
            }
        }
        Err(Diagnostic::runtime(
            format!("Unknown variable '{}'", name),
            span,
        ))
    }

    pub fn declared_type(&self, name: &str, span: Span) -> Result<DeclaredType, Diagnostic> {
        let name = self.resolve_name(name);
        for scope in self.scopes.iter().rev() {
            if let Some(variable) = scope.get(&name) {
                return Ok(variable.declared_type.clone());
            }
        }
        Err(Diagnostic::runtime(
            format!("Unknown variable '{}'", name),
            span,
        ))
    }

    pub fn file_path(&self, name: &str, span: Span) -> Result<String, Diagnostic> {
        let variable = self
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .ok_or_else(|| Diagnostic::runtime(format!("Unknown variable '{}'", name), span))?;
        match &variable.value {
            Value::TextFile(path) | Value::BinaryFile(path) => {
                if path.is_empty() {
                    Err(Diagnostic::runtime(
                        format!(
                            "File variable '{}' has no path; assign a path before Ouvrir",
                            name
                        ),
                        span,
                    ))
                } else {
                    Ok(path.clone())
                }
            }
            _ => Err(Diagnostic::runtime(
                format!("Variable '{}' is not a file", name),
                span,
            )),
        }
    }

    pub fn assign(&mut self, name: &str, value: Value, span: Span) -> Result<(), Diagnostic> {
        self.ensure_mutable(name, span)?;
        let name = self.resolve_name(name);
        for scope in self.scopes.iter_mut().rev() {
            if let Some(variable) = scope.get_mut(&name) {
                let mut value = match &variable.declared_type {
                    DeclaredType::Simple(simple) => value.coerce_to_simple_type(*simple),
                    _ => value,
                };
                if let (DeclaredType::Array(array_type), Value::Array(array)) =
                    (&variable.declared_type, &mut value)
                {
                    array.rebind_to(array_type);
                }
                if !types_match(&variable.declared_type, &value) {
                    let actual = value_type_name(&value);
                    let declared = declared_type_name(&variable.declared_type);
                    return Err(Diagnostic::type_error(
                        format!(
                            "Cannot assign {} value to variable '{}' declared as {}",
                            actual, name, declared
                        ),
                        span,
                    ));
                }
                if matches!(variable.declared_type, DeclaredType::TextFile)
                    && matches!(&value, Value::String(_))
                {
                    if let Value::String(path) = &value {
                        variable.value = Value::TextFile(path.clone());
                    }
                    return Ok(());
                }
                if matches!(variable.declared_type, DeclaredType::BinaryFile(_))
                    && matches!(&value, Value::String(_))
                {
                    if let Value::String(path) = &value {
                        variable.value = Value::BinaryFile(path.clone());
                    }
                    return Ok(());
                }
                variable.value = value;
                return Ok(());
            }
        }
        Err(Diagnostic::runtime(
            format!("Unknown variable '{}'", name),
            span,
        ))
    }

    pub fn get_array_element(
        &self,
        name: &str,
        indexes: &[i64],
        span: Span,
    ) -> Result<Value, Diagnostic> {
        let variable = self
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .ok_or_else(|| Diagnostic::runtime(format!("Unknown variable '{}'", name), span))?;
        let DeclaredType::Array(array_type) = &variable.declared_type else {
            return Err(Diagnostic::runtime(
                format!("Variable '{}' is not an array", name),
                span,
            ));
        };
        if indexes.len() != array_type.dimensions.len() {
            return Err(Diagnostic::runtime(
                format!(
                    "Array '{}' requires {} indexes, but {} were provided",
                    name,
                    array_type.dimensions.len(),
                    indexes.len()
                ),
                span,
            ));
        }
        let Value::Array(array) = &variable.value else {
            return Err(Diagnostic::runtime(
                format!("Variable '{}' has invalid array storage", name),
                span,
            ));
        };
        for (index, (lower, upper)) in indexes.iter().zip(array_type.dimensions.iter()) {
            if index < lower || index > upper {
                return Err(Diagnostic::runtime(
                    format!(
                        "Array index {} is outside bounds {}..{} for array '{}'",
                        index, lower, upper, name
                    ),
                    span,
                ));
            }
        }
        let flat = array
            .flat_index(indexes)
            .ok_or_else(|| Diagnostic::runtime("Invalid array index", span))?;
        array.elements[flat].clone().ok_or_else(|| {
            Diagnostic::runtime(
                format!("Array element '{}' has not been initialized", name),
                span,
            )
        })
    }

    pub fn assign_array_element(
        &mut self,
        name: &str,
        indexes: &[i64],
        value: Value,
        span: Span,
    ) -> Result<(), Diagnostic> {
        self.ensure_mutable(name, span)?;
        for scope in self.scopes.iter_mut().rev() {
            if let Some(variable) = scope.get_mut(name) {
                let DeclaredType::Array(array_type) = &variable.declared_type else {
                    return Err(Diagnostic::runtime(
                        format!("Variable '{}' is not an array", name),
                        span,
                    ));
                };
                if indexes.len() != array_type.dimensions.len() {
                    return Err(Diagnostic::runtime(
                        format!(
                            "Array '{}' requires {} indexes, but {} were provided",
                            name,
                            array_type.dimensions.len(),
                            indexes.len()
                        ),
                        span,
                    ));
                }
                for (index, (lower, upper)) in indexes.iter().zip(array_type.dimensions.iter()) {
                    if index < lower || index > upper {
                        return Err(Diagnostic::runtime(
                            format!(
                                "Array index {} is outside bounds {}..{} for array '{}'",
                                index, lower, upper, name
                            ),
                            span,
                        ));
                    }
                }
                let value = match &array_type.element_type {
                    ArrayElementType::Simple(simple) => value.coerce_to_simple_type(*simple),
                    ArrayElementType::Struct(_) => value,
                };
                if !array_element_matches(&array_type.element_type, &value) {
                    return Err(Diagnostic::type_error(
                        format!(
                            "Cannot assign {} to element of array '{}' ({} expected)",
                            value.type_name(),
                            name,
                            array_type.element_type
                        ),
                        span,
                    ));
                }
                let Value::Array(array) = &mut variable.value else {
                    return Err(Diagnostic::runtime(
                        format!("Variable '{}' has invalid array storage", name),
                        span,
                    ));
                };
                let flat = array
                    .flat_index(indexes)
                    .ok_or_else(|| Diagnostic::runtime("Invalid array index", span))?;
                array.elements[flat] = Some(value);
                return Ok(());
            }
        }
        Err(Diagnostic::runtime(
            format!("Unknown variable '{}'", name),
            span,
        ))
    }

    pub fn get_struct_field(
        &self,
        name: &str,
        field: &str,
        span: Span,
    ) -> Result<Value, Diagnostic> {
        let variable = self
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .ok_or_else(|| Diagnostic::runtime(format!("Unknown variable '{}'", name), span))?;
        let Value::Struct(value) = &variable.value else {
            return Err(Diagnostic::runtime(
                format!("Variable '{}' is not a structure", name),
                span,
            ));
        };
        let mut current = Value::Struct(value.clone());
        for part in field.split('.') {
            let Value::Struct(s) = current else {
                return Err(Diagnostic::runtime(
                    format!("Cannot access field '{}' on non-structure", part),
                    span,
                ));
            };
            current = s
                .fields
                .get(&part.to_ascii_lowercase())
                .cloned()
                .ok_or_else(|| {
                    Diagnostic::runtime(format!("Unknown field '{}.{}'", name, part), span)
                })?;
        }
        Ok(current)
    }

    pub fn assign_struct_field(
        &mut self,
        name: &str,
        field: &str,
        value: Value,
        span: Span,
    ) -> Result<(), Diagnostic> {
        self.ensure_mutable(name, span)?;
        for scope in self.scopes.iter_mut().rev() {
            if let Some(variable) = scope.get_mut(name) {
                let Value::Struct(struct_value) = &mut variable.value else {
                    return Err(Diagnostic::runtime(
                        format!("Variable '{}' is not a structure", name),
                        span,
                    ));
                };
                let parts: Vec<_> = field.split('.').collect();
                let mut current = struct_value;
                for part in &parts[..parts.len() - 1] {
                    let Some(Value::Struct(next)) =
                        current.fields.get_mut(&part.to_ascii_lowercase())
                    else {
                        return Err(Diagnostic::runtime(
                            format!("Cannot access nested field '{}'", part),
                            span,
                        ));
                    };
                    current = next;
                }
                current
                    .fields
                    .insert(parts[parts.len() - 1].to_ascii_lowercase(), value);
                return Ok(());
            }
        }
        Err(Diagnostic::runtime(
            format!("Unknown variable '{}'", name),
            span,
        ))
    }
}

fn types_match(declared: &DeclaredType, value: &Value) -> bool {
    match (declared, value) {
        (DeclaredType::Simple(simple), value) => value.matches_simple_type(*simple),
        (DeclaredType::Array(array), Value::Array(value)) => {
            array.is_assignment_compatible_with(&value.array_type)
        }
        (DeclaredType::Struct(name), Value::Struct(value)) => {
            name.eq_ignore_ascii_case(&value.type_name)
        }
        (DeclaredType::TextFile, Value::TextFile(_)) => true,
        (DeclaredType::TextFile, Value::String(_)) => true,
        (DeclaredType::BinaryFile(_), Value::BinaryFile(_)) => true,
        (DeclaredType::BinaryFile(_), Value::String(_)) => true,
        (DeclaredType::BinaryFile(record), Value::Struct(value)) => {
            record.eq_ignore_ascii_case(&value.type_name)
        }
        _ => false,
    }
}

fn value_type_name(value: &Value) -> &'static str {
    match value {
        Value::Integer(_) => "entier",
        Value::Real(_) => "reel",
        Value::String(_) => "chaine",
        Value::Boolean(_) => "booleen",
        Value::Character(_) => "caractere",
        Value::Array(_) => "tableau",
        Value::Struct(_) => "struct",
        Value::TextFile(_) => "Fichier texte",
        Value::BinaryFile(_) => "Fichier binaire",
    }
}

fn declared_type_name(declared: &DeclaredType) -> String {
    match declared {
        DeclaredType::Simple(simple) => simple.to_string(),
        DeclaredType::Array(array) => format!("tableau de {}", array.element_type),
        DeclaredType::Struct(name) => name.clone(),
        DeclaredType::TextFile => "Fichier texte".to_string(),
        DeclaredType::BinaryFile(record) => format!("Fichier binaire de {}", record),
    }
}
