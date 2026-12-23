use crate::ast::{AssignmentTarget, BinaryOperator, Expression, Program, Statement, UnaryOperator};

fn is_mutable_lvalue(expression: &Expression) -> bool {
    matches!(
        expression,
        Expression::Variable { .. }
            | Expression::ArrayAccess { .. }
            | Expression::StructField { .. }
            | Expression::ArrayElementField { .. }
    )
}
use crate::diagnostics::Diagnostic;
use crate::types::{ArrayElementType, ArrayType, DeclaredType, SimpleType};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemanticType {
    Integer,
    Real,
    String,
    Boolean,
    Character,
    Array(ArrayType),
    Struct(String),
    TextFile,
    BinaryFile(String),
}

impl SemanticType {
    fn compatible_assignment(&self, actual: &Self) -> bool {
        match (self, actual) {
            (Self::Real, Self::Integer) => true,
            (Self::String, Self::Character) => true,
            (Self::Struct(name), Self::Struct(actual)) => name.eq_ignore_ascii_case(actual),
            (Self::Array(expected), Self::Array(found)) => {
                expected.is_assignment_compatible_with(found)
            }
            (Self::BinaryFile(name), Self::BinaryFile(found)) => name.eq_ignore_ascii_case(found),
            (Self::TextFile | Self::BinaryFile(_), Self::String) => true,
            _ => self == actual,
        }
    }
}

impl std::fmt::Display for SemanticType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Integer => f.write_str("entier"),
            Self::Real => f.write_str("reel"),
            Self::String => f.write_str("chaine"),
            Self::Boolean => f.write_str("booleen"),
            Self::Character => f.write_str("caractere"),
            Self::Array(array) => write!(f, "tableau de {}", array.element_type),
            Self::Struct(name) => f.write_str(name),
            Self::TextFile => f.write_str("Fichier texte"),
            Self::BinaryFile(name) => write!(f, "Fichier binaire de {}", name),
        }
    }
}

impl From<&DeclaredType> for SemanticType {
    fn from(value: &DeclaredType) -> Self {
        match value {
            DeclaredType::Simple(SimpleType::Integer) => Self::Integer,
            DeclaredType::Simple(SimpleType::Real) => Self::Real,
            DeclaredType::Simple(SimpleType::String) => Self::String,
            DeclaredType::Simple(SimpleType::Boolean) => Self::Boolean,
            DeclaredType::Simple(SimpleType::Character) => Self::Character,
            DeclaredType::Array(array) => Self::Array(array.clone()),
            DeclaredType::Struct(name) => Self::Struct(name.clone()),
            DeclaredType::TextFile => Self::TextFile,
            DeclaredType::BinaryFile(name) => Self::BinaryFile(name.clone()),
        }
    }
}

#[derive(Clone)]
struct Scope {
    variables: HashMap<String, (SemanticType, crate::lexer::Span)>,
    constants: HashSet<String>,
}

pub struct SemanticAnalyzer {
    diagnostics: Vec<Diagnostic>,
    diagnostics_keys: HashSet<String>,
    global: Scope,
    array_types: HashMap<String, ArrayType>,
    struct_types: HashMap<String, Vec<(String, DeclaredType, crate::lexer::Span)>>,
    procedures: HashMap<String, crate::ast::ProcedureDeclaration>,
    functions: HashMap<String, crate::ast::FunctionDeclaration>,
    native_signatures: HashMap<String, crate::interpreter::NativeSignature>,
}

impl SemanticAnalyzer {
    fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
            diagnostics_keys: HashSet::new(),
            global: Scope {
                variables: HashMap::new(),
                constants: HashSet::new(),
            },
            array_types: HashMap::new(),
            struct_types: HashMap::new(),
            procedures: HashMap::new(),
            functions: HashMap::new(),
            native_signatures: HashMap::new(),
        }
    }

    fn add(&mut self, category: &'static str, message: String, span: crate::lexer::Span) {
        let key = format!("{}:{}:{}:{}", category, span.start, span.end, message);
        if self.diagnostics_keys.insert(key) {
            let diagnostic = match category {
                "Type error" => Diagnostic::semantic_type_error(message, span),
                "Semantic error" => Diagnostic::semantic(message, span),
                "Import error" => Diagnostic::import(message, span),
                _ => Diagnostic::runtime(message, span),
            };
            self.diagnostics.push(diagnostic);
        }
    }

    fn variable(&self, scopes: &[Scope], name: &str) -> Option<SemanticType> {
        for scope in scopes.iter().rev() {
            if let Some((type_name, _)) = scope.variables.get(name) {
                return Some(type_name.clone());
            }
        }
        None
    }

    fn is_constant(&self, scopes: &[Scope], name: &str) -> bool {
        scopes
            .iter()
            .rev()
            .find(|scope| scope.variables.contains_key(name))
            .is_some_and(|scope| scope.constants.contains(name))
    }

    fn resolve_field_path(
        &mut self,
        mut ty: SemanticType,
        path: &str,
        span: crate::lexer::Span,
    ) -> Option<SemanticType> {
        for field in path.split('.') {
            let SemanticType::Struct(type_name) = ty else {
                self.add(
                    "Type error",
                    format!("Cannot access field '{}' on non-structure value", field),
                    span,
                );
                return None;
            };
            let Some(fields) = self.struct_types.get(&type_name.to_ascii_lowercase()) else {
                self.add(
                    "Semantic error",
                    format!("Unknown structure type '{}'", type_name),
                    span,
                );
                return None;
            };
            let Some((_, field_type, _)) = fields
                .iter()
                .find(|(name, _, _)| name.eq_ignore_ascii_case(field))
            else {
                self.add(
                    "Semantic error",
                    format!("Structure '{}' has no field '{}'", type_name, field),
                    span,
                );
                return None;
            };
            ty = SemanticType::from(field_type);
        }
        Some(ty)
    }

    fn check_array_indexes(
        &mut self,
        name: &str,
        array: &ArrayType,
        indexes: &[Expression],
        scopes: &[Scope],
        function_name: Option<&str>,
        span: crate::lexer::Span,
    ) {
        if indexes.len() != array.dimensions.len() {
            self.add(
                "Type error",
                format!(
                    "Array '{}' requires {} indexes, but {} were provided",
                    name,
                    array.dimensions.len(),
                    indexes.len()
                ),
                span,
            );
        }
        for index in indexes {
            if let Some(actual) = self.expression(index, scopes, function_name) {
                if actual != SemanticType::Integer {
                    self.add(
                        "Type error",
                        format!("Array index must evaluate to entier, found {}", actual),
                        index.span(),
                    );
                }
            }
        }
    }

    fn declare_variable(
        &mut self,
        scopes: &mut [Scope],
        name: &str,
        type_name: &DeclaredType,
        span: crate::lexer::Span,
    ) {
        let scope = scopes.last_mut();
        let Some(scope) = scope else { return };
        if scope.variables.contains_key(name) {
            self.add(
                "Semantic error",
                format!("Duplicate variable declaration '{}'", name),
                span,
            );
        } else {
            scope
                .variables
                .insert(name.to_string(), (SemanticType::from(type_name), span));
        }
    }

    fn expression(
        &mut self,
        expression: &Expression,
        scopes: &[Scope],
        function_name: Option<&str>,
    ) -> Option<SemanticType> {
        match expression {
            Expression::Integer(_) => Some(SemanticType::Integer),
            Expression::Real(_) => Some(SemanticType::Real),
            Expression::String(_) => Some(SemanticType::String),
            Expression::Boolean(_) => Some(SemanticType::Boolean),
            Expression::Character(_) => Some(SemanticType::Character),
            Expression::Variable { name, .. } => {
                if let Some(type_name) = self.variable(scopes, name) {
                    Some(type_name)
                } else {
                    if let Some(function_name) = function_name {
                        if function_name == name {
                            if let Some(function) = self.functions.get(function_name) {
                                return Some(SemanticType::from(&function.return_type));
                            }
                        }
                    }
                    let span = expression.span();
                    self.add(
                        "Semantic error",
                        format!("Undefined variable '{}'", name),
                        span,
                    );
                    None
                }
            }
            Expression::ArrayAccess {
                name,
                indexes,
                span,
            } => {
                let Some(value_type) = self.variable(scopes, name) else {
                    self.add(
                        "Semantic error",
                        format!("Undefined variable '{}'", name),
                        *span,
                    );
                    return None;
                };
                match value_type {
                    SemanticType::String => {
                        if indexes.len() != 1 {
                            self.add(
                                "Type error",
                                format!("String '{}' requires exactly one character index", name),
                                *span,
                            );
                            return None;
                        }
                        if let Some(actual) = self.expression(&indexes[0], scopes, function_name) {
                            if actual != SemanticType::Integer {
                                self.add(
                                    "Type error",
                                    format!(
                                        "String index must evaluate to entier, found {}",
                                        actual
                                    ),
                                    indexes[0].span(),
                                );
                            }
                        }
                        Some(SemanticType::Character)
                    }
                    SemanticType::Array(array) => {
                        self.check_array_indexes(
                            name,
                            &array,
                            indexes,
                            scopes,
                            function_name,
                            *span,
                        );
                        Some(SemanticType::from(&array.element_type.declared_type()))
                    }
                    _ => {
                        self.add(
                            "Type error",
                            format!("Cannot index non-array or non-string variable '{}'", name),
                            *span,
                        );
                        None
                    }
                }
            }
            Expression::ArrayElementField {
                name,
                indexes,
                field,
                span,
            } => {
                let Some(array_type) = self.variable(scopes, name) else {
                    self.add(
                        "Semantic error",
                        format!("Undefined variable '{}'", name),
                        *span,
                    );
                    return None;
                };
                let SemanticType::Array(array) = array_type else {
                    self.add(
                        "Type error",
                        format!("Cannot index non-array variable '{}'", name),
                        *span,
                    );
                    return None;
                };
                self.check_array_indexes(name, &array, indexes, scopes, function_name, *span);
                let ArrayElementType::Struct(type_name) = &array.element_type else {
                    self.add(
                        "Type error",
                        format!("Array '{}' does not contain structures", name),
                        *span,
                    );
                    return None;
                };
                self.resolve_field_path(SemanticType::Struct(type_name.clone()), field, *span)
            }
            Expression::StructField { name, field, span } => {
                let Some(struct_type) = self.variable(scopes, name) else {
                    self.add(
                        "Semantic error",
                        format!("Undefined variable '{}'", name),
                        *span,
                    );
                    return None;
                };
                self.resolve_field_path(struct_type, field, *span)
            }
            Expression::Unary {
                operator,
                operand,
                span,
            } => {
                let operand_type = self.expression(operand, scopes, function_name);
                match (operator, operand_type) {
                    (UnaryOperator::Negate, Some(SemanticType::Integer)) => {
                        Some(SemanticType::Integer)
                    }
                    (UnaryOperator::Negate, Some(SemanticType::Real)) => Some(SemanticType::Real),
                    (UnaryOperator::Negate, Some(actual)) => {
                        self.add(
                            "Type error",
                            format!("Unary '-' requires a numeric operand, found {}", actual),
                            *span,
                        );
                        None
                    }
                    (UnaryOperator::Not, Some(SemanticType::Boolean)) => {
                        Some(SemanticType::Boolean)
                    }
                    (UnaryOperator::Not, Some(actual)) => {
                        self.add(
                            "Type error",
                            format!("Operator 'non' requires booleen, found {}", actual),
                            *span,
                        );
                        None
                    }
                    _ => None,
                }
            }
            Expression::Binary {
                left,
                operator,
                right,
                span,
            } => {
                let left_type = self.expression(left, scopes, function_name);
                let right_type = self.expression(right, scopes, function_name);
                self.binary_type(*operator, left_type, right_type, *span)
            }
            Expression::Call {
                name,
                arguments,
                span,
            } => self.call_expression(name, arguments, scopes, function_name, *span),
            crate::ast::Expression::EOF { file, span } => match self.variable(scopes, file) {
                Some(SemanticType::TextFile) | Some(SemanticType::BinaryFile(_)) => {
                    Some(SemanticType::Boolean)
                }
                Some(actual) => {
                    self.add(
                        "Type error",
                        format!("EOF requires a file variable, found {}", actual),
                        *span,
                    );
                    None
                }
                None => {
                    self.add(
                        "Semantic error",
                        format!("Undefined file variable '{}'", file),
                        *span,
                    );
                    None
                }
            },
        }
    }

    fn binary_type(
        &mut self,
        operator: BinaryOperator,
        left: Option<SemanticType>,
        right: Option<SemanticType>,
        span: crate::lexer::Span,
    ) -> Option<SemanticType> {
        let (Some(left), Some(right)) = (left, right) else {
            return None;
        };
        match operator {
            BinaryOperator::Add => {
                if matches!(
                    (&left, &right),
                    (SemanticType::String, SemanticType::String)
                        | (SemanticType::String, SemanticType::Character)
                        | (SemanticType::Character, SemanticType::String)
                ) {
                    Some(SemanticType::String)
                } else if matches!(left, SemanticType::Integer | SemanticType::Real)
                    && matches!(right, SemanticType::Integer | SemanticType::Real)
                {
                    Some(
                        if left == SemanticType::Real || right == SemanticType::Real {
                            SemanticType::Real
                        } else {
                            SemanticType::Integer
                        },
                    )
                } else {
                    self.add(
                        "Type error",
                        format!("Operator '+' cannot use {} and {}", left, right),
                        span,
                    );
                    None
                }
            }
            BinaryOperator::Subtract | BinaryOperator::Multiply | BinaryOperator::Power => {
                if matches!(left, SemanticType::Integer | SemanticType::Real)
                    && matches!(right, SemanticType::Integer | SemanticType::Real)
                {
                    Some(
                        if left == SemanticType::Real || right == SemanticType::Real {
                            SemanticType::Real
                        } else {
                            SemanticType::Integer
                        },
                    )
                } else {
                    self.add(
                        "Type error",
                        format!(
                            "Operator requires numeric operands, found {} and {}",
                            left, right
                        ),
                        span,
                    );
                    None
                }
            }
            BinaryOperator::Divide => {
                if matches!(left, SemanticType::Integer | SemanticType::Real)
                    && matches!(right, SemanticType::Integer | SemanticType::Real)
                {
                    Some(
                        if left == SemanticType::Real || right == SemanticType::Real {
                            SemanticType::Real
                        } else {
                            SemanticType::Integer
                        },
                    )
                } else {
                    self.add(
                        "Type error",
                        format!(
                            "Operator '/' requires numeric operands, found {} and {}",
                            left, right
                        ),
                        span,
                    );
                    None
                }
            }
            BinaryOperator::IntegerDivide => {
                if left == SemanticType::Integer && right == SemanticType::Integer {
                    Some(SemanticType::Integer)
                } else {
                    self.add(
                        "Type error",
                        format!(
                            "Operator 'div' requires two entier operands, found {} and {}",
                            left, right
                        ),
                        span,
                    );
                    None
                }
            }
            BinaryOperator::Modulo | BinaryOperator::PercentModulo => {
                if left == SemanticType::Integer && right == SemanticType::Integer {
                    Some(SemanticType::Integer)
                } else {
                    self.add(
                        "Type error",
                        format!(
                            "Operator '{}' requires two entier operands, found {} and {}",
                            if operator == BinaryOperator::Modulo {
                                "mod"
                            } else {
                                "%"
                            },
                            left,
                            right
                        ),
                        span,
                    );
                    None
                }
            }
            BinaryOperator::Equal | BinaryOperator::NotEqual => {
                if left.compatible_assignment(&right) || right.compatible_assignment(&left) {
                    Some(SemanticType::Boolean)
                } else {
                    self.add(
                        "Type error",
                        format!("Cannot compare incompatible types {} and {}", left, right),
                        span,
                    );
                    None
                }
            }
            BinaryOperator::Less
            | BinaryOperator::Greater
            | BinaryOperator::LessEqual
            | BinaryOperator::GreaterEqual => {
                let numeric = matches!(left, SemanticType::Integer | SemanticType::Real)
                    && matches!(right, SemanticType::Integer | SemanticType::Real);
                let strings = left == SemanticType::String && right == SemanticType::String;
                if numeric || strings {
                    Some(SemanticType::Boolean)
                } else {
                    self.add(
                        "Type error",
                        format!("Cannot compare {} and {}", left, right),
                        span,
                    );
                    None
                }
            }
            BinaryOperator::And | BinaryOperator::Or => {
                if left == SemanticType::Boolean && right == SemanticType::Boolean {
                    Some(SemanticType::Boolean)
                } else {
                    self.add(
                        "Type error",
                        format!(
                            "Logical operator requires booleen operands, found {} and {}",
                            left, right
                        ),
                        span,
                    );
                    None
                }
            }
        }
    }

    fn call_expression(
        &mut self,
        name: &str,
        arguments: &[Expression],
        scopes: &[Scope],
        function_name: Option<&str>,
        span: crate::lexer::Span,
    ) -> Option<SemanticType> {
        if !self.functions.contains_key(name)
            && (crate::builtins::is_mutating_procedure(name)
                || crate::builtins::is_mutating_call(name, arguments.len()))
        {
            self.add(
                "Type error",
                format!("Procedure '{}' cannot be used as an expression", name),
                span,
            );
            return None;
        }
        let argument_types: Vec<Option<SemanticType>> = arguments
            .iter()
            .map(|argument| self.expression(argument, scopes, function_name))
            .collect();
        if crate::builtins::is_builtin(name) && !self.functions.contains_key(name) {
            let expected = builtin_signature(name);
            if let Some((minimum, maximum, types, result)) = expected {
                if arguments.len() < minimum || arguments.len() > maximum {
                    let expected_count = if minimum == maximum {
                        format!("{}", minimum)
                    } else {
                        format!("between {} and {}", minimum, maximum)
                    };
                    self.add(
                        "Type error",
                        format!(
                            "Built-in '{}' expects {} argument(s), but {} were provided",
                            name,
                            expected_count,
                            arguments.len()
                        ),
                        span,
                    );
                }
                for (index, actual) in argument_types.iter().enumerate() {
                    if index < types.len() {
                        if let Some(actual) = actual {
                            if !builtin_type_matches(types[index], actual.clone()) {
                                self.add(
                                    "Type error",
                                    format!(
                                        "Built-in '{}' argument {} expects {}, found {}",
                                        name,
                                        index + 1,
                                        types[index],
                                        actual
                                    ),
                                    arguments[index].span(),
                                );
                            }
                        }
                    }
                }
                if let Some(result) = builtin_result(name, &argument_types) {
                    return result;
                }
                return result;
            }
        }
        if let Some(procedure) = self.procedures.get(name) {
            self.add(
                "Type error",
                format!(
                    "Procedure '{}' cannot be used as an expression",
                    procedure.name
                ),
                span,
            );
            return None;
        }
        let Some(function) = self.functions.get(name).cloned() else {
            if let Some(signature) = self
                .native_signatures
                .get(&name.to_ascii_lowercase())
                .cloned()
            {
                return self.native_call(&signature, arguments, scopes, function_name, span, true);
            }
            self.add(
                "Semantic error",
                format!("Undefined function '{}'", name),
                span,
            );
            return None;
        };
        if function.parameters.len() != arguments.len() {
            self.add(
                "Type error",
                format!(
                    "Function '{}' expects {} arguments, but {} were provided",
                    name,
                    function.parameters.len(),
                    arguments.len()
                ),
                span,
            );
        }
        for (index, parameter) in function.parameters.iter().enumerate() {
            if parameter.by_reference
                && arguments.get(index).is_some_and(|arg| {
                    !is_mutable_lvalue(arg)
                        || matches!(arg, Expression::Variable { name: n, .. } if self.is_constant(scopes, n))
                })
            {
                self.add(
                    "Semantic error",
                    if arguments.get(index).is_some_and(
                        |arg| matches!(arg, Expression::Variable { name: n, .. } if self.is_constant(scopes, n)),
                    ) {
                        format!("Constant cannot be passed to var parameter of '{}'", name)
                    } else {
                        format!(
                            "Argument {} for '{}' must be a mutable lvalue for var parameter",
                            index + 1,
                            name
                        )
                    },
                    arguments[index].span(),
                );
            }
            if let Some(actual) = argument_types.get(index).and_then(|value| value.clone()) {
                let expected = SemanticType::from(&parameter.type_name);
                if !expected.compatible_assignment(&actual) {
                    self.add(
                        "Type error",
                        format!(
                            "Argument {} for '{}' expects {}, found {}",
                            index + 1,
                            name,
                            expected,
                            actual
                        ),
                        arguments[index].span(),
                    );
                }
            }
        }
        Some(SemanticType::from(&function.return_type))
    }

    fn native_call(
        &mut self,
        signature: &crate::interpreter::NativeSignature,
        arguments: &[Expression],
        scopes: &[Scope],
        function_name: Option<&str>,
        span: crate::lexer::Span,
        expression_context: bool,
    ) -> Option<SemanticType> {
        let argument_types: Vec<_> = arguments
            .iter()
            .map(|argument| self.expression(argument, scopes, function_name))
            .collect();
        if arguments.len() != signature.parameters.len() {
            self.add(
                "Type error",
                format!(
                    "Native function '{}' expects {} argument(s), but {} were provided",
                    signature.name,
                    signature.parameters.len(),
                    arguments.len()
                ),
                span,
            );
        }
        for (index, expected) in signature.parameters.iter().enumerate() {
            if let Some(actual) = argument_types.get(index).and_then(Clone::clone) {
                let expected = SemanticType::from(expected);
                if !expected.compatible_assignment(&actual) {
                    self.add(
                        "Type error",
                        format!(
                            "Native function '{}' argument {} expects {}, found {}",
                            signature.name,
                            index + 1,
                            expected,
                            actual
                        ),
                        arguments[index].span(),
                    );
                }
            }
        }
        match &signature.return_type {
            Some(return_type) => Some(SemanticType::from(return_type)),
            None if expression_context => {
                self.add(
                    "Type error",
                    format!(
                        "Native procedure '{}' cannot be used as an expression",
                        signature.name
                    ),
                    span,
                );
                None
            }
            None => None,
        }
    }

    fn check_mutating_builtin_statement(
        &mut self,
        name: &str,
        arguments: &[Expression],
        scopes: &[Scope],
        function_name: Option<&str>,
        span: crate::lexer::Span,
    ) {
        let normalized = name.to_ascii_lowercase();
        let (expected_count, target_index) = match normalized.as_str() {
            "efface" => (3, 0),
            "insert" => (3, 1),
            "convch" => (2, 1),
            _ => return,
        };
        if arguments.len() != expected_count {
            self.add(
                "Type error",
                format!(
                    "Built-in '{}' expects {} argument(s), but {} were provided",
                    name,
                    expected_count,
                    arguments.len()
                ),
                span,
            );
            return;
        }

        self.check_mutable_string_target(
            name,
            &arguments[target_index],
            scopes,
            function_name,
            span,
        );

        for (index, argument) in arguments.iter().enumerate() {
            if index == target_index {
                continue;
            }
            let expected = match (normalized.as_str(), index) {
                ("efface", 1 | 2) | ("insert", 2) => BuiltinArgument::Integer,
                ("insert", 0) => BuiltinArgument::String,
                ("convch", 0) => BuiltinArgument::StringConvertible,
                _ => continue,
            };
            if let Some(actual) = self.expression(argument, scopes, function_name) {
                if !builtin_type_matches(expected, actual.clone()) {
                    self.add(
                        "Type error",
                        format!(
                            "Built-in '{}' argument {} expects {}, found {}",
                            name,
                            index + 1,
                            expected,
                            actual
                        ),
                        argument.span(),
                    );
                }
            }
        }
    }

    fn check_mutable_string_target(
        &mut self,
        name: &str,
        argument: &Expression,
        scopes: &[Scope],
        function_name: Option<&str>,
        span: crate::lexer::Span,
    ) {
        let Expression::Variable { name: variable, .. } = argument else {
            let _ = self.expression(argument, scopes, function_name);
            self.add(
                "Type error",
                format!(
                    "Built-in '{}' requires a mutable chaine variable as its destination",
                    name
                ),
                span,
            );
            return;
        };
        match self.variable(scopes, variable) {
            Some(SemanticType::String) => {}
            Some(actual) => self.add(
                "Type error",
                format!(
                    "Built-in '{}' destination '{}' must be chaine, found {}",
                    name, variable, actual
                ),
                span,
            ),
            None => self.add(
                "Semantic error",
                format!("Undefined variable '{}'", variable),
                span,
            ),
        }
    }

    fn statements(
        &mut self,
        statements: &[Statement],
        scopes: &mut Vec<Scope>,
        function_name: Option<&str>,
    ) {
        for statement in statements {
            self.statement(statement, scopes, function_name);
        }
    }

    fn statement(
        &mut self,
        statement: &Statement,
        scopes: &mut Vec<Scope>,
        function_name: Option<&str>,
    ) {
        match statement {
            Statement::Assignment {
                target,
                value,
                span,
            } => {
                let root_name = match target {
                    AssignmentTarget::Variable(n)
                    | AssignmentTarget::ArrayElement { name: n, .. }
                    | AssignmentTarget::StructField { name: n, .. }
                    | AssignmentTarget::ArrayElementField { name: n, .. } => n,
                };
                if self.is_constant(scopes, root_name) {
                    self.add(
                        "Semantic error",
                        format!("Cannot assign to constant '{}'", root_name),
                        *span,
                    );
                }
                let actual = self.expression(value, scopes, function_name);
                match target {
                    AssignmentTarget::Variable(name) => {
                        if let Some(expected) = self.variable(scopes, name) {
                            if let Some(actual) = actual {
                                if !expected.compatible_assignment(&actual) {
                                    self.add(
                                        "Type error",
                                        format!(
                                            "Cannot assign {} to variable '{}' declared as {}",
                                            actual, name, expected
                                        ),
                                        *span,
                                    );
                                }
                            }
                        } else if let Some(function_name) = function_name {
                            if function_name == name {
                                if let Some(function) = self.functions.get(function_name) {
                                    let expected = SemanticType::from(&function.return_type);
                                    if let Some(actual) = actual {
                                        if !expected.compatible_assignment(&actual) {
                                            self.add("Type error", format!("Cannot assign {} to function '{}' return type {}", actual, name, expected), *span);
                                        }
                                    }
                                }
                            } else {
                                self.add(
                                    "Semantic error",
                                    format!("Undefined variable '{}'", name),
                                    *span,
                                );
                            }
                        } else {
                            self.add(
                                "Semantic error",
                                format!("Undefined variable '{}'", name),
                                *span,
                            );
                        }
                    }
                    AssignmentTarget::ArrayElement {
                        name,
                        indexes,
                        span: index_span,
                    } => {
                        let Some(expected_array) = self.variable(scopes, name) else {
                            self.add(
                                "Semantic error",
                                format!("Undefined variable '{}'", name),
                                *span,
                            );
                            return;
                        };
                        let SemanticType::Array(array) = expected_array else {
                            self.add(
                                "Type error",
                                format!("Cannot index non-array variable '{}'", name),
                                *span,
                            );
                            return;
                        };
                        self.check_array_indexes(
                            name,
                            &array,
                            indexes,
                            scopes,
                            function_name,
                            *index_span,
                        );
                        if let Some(actual) = actual {
                            let expected = SemanticType::from(&array.element_type.declared_type());
                            if !expected.compatible_assignment(&actual) {
                                self.add(
                                    "Type error",
                                    format!(
                                        "Cannot assign {} to array element '{}' declared as {}",
                                        actual, name, expected
                                    ),
                                    *index_span,
                                );
                            }
                        }
                    }
                    AssignmentTarget::ArrayElementField {
                        name,
                        indexes,
                        field,
                        span: field_span,
                    } => {
                        let Some(array_type) = self.variable(scopes, name) else {
                            self.add(
                                "Semantic error",
                                format!("Undefined variable '{}'", name),
                                *field_span,
                            );
                            return;
                        };
                        let SemanticType::Array(array) = array_type else {
                            self.add(
                                "Type error",
                                format!("Cannot index non-array variable '{}'", name),
                                *field_span,
                            );
                            return;
                        };
                        self.check_array_indexes(
                            name,
                            &array,
                            indexes,
                            scopes,
                            function_name,
                            *field_span,
                        );
                        let ArrayElementType::Struct(type_name) = &array.element_type else {
                            self.add(
                                "Type error",
                                format!("Array '{}' does not contain structures", name),
                                *field_span,
                            );
                            return;
                        };
                        if let Some(expected) = self.resolve_field_path(
                            SemanticType::Struct(type_name.clone()),
                            field,
                            *field_span,
                        ) {
                            if let Some(actual) = actual {
                                if !expected.compatible_assignment(&actual) {
                                    self.add(
                                        "Type error",
                                        format!(
                                            "Cannot assign {} to field '{}[...].{}' declared as {}",
                                            actual, name, field, expected
                                        ),
                                        *field_span,
                                    );
                                }
                            }
                        }
                    }
                    AssignmentTarget::StructField {
                        name,
                        field,
                        span: field_span,
                    } => {
                        let Some(type_name) = self.variable(scopes, name) else {
                            self.add(
                                "Semantic error",
                                format!("Undefined variable '{}'", name),
                                *field_span,
                            );
                            return;
                        };
                        let SemanticType::Struct(type_name) = type_name else {
                            self.add(
                                "Type error",
                                format!(
                                    "Cannot assign field '{}' on non-structure variable '{}'",
                                    field, name
                                ),
                                *field_span,
                            );
                            return;
                        };
                        if let Some(expected) = self.resolve_field_path(
                            SemanticType::Struct(type_name.clone()),
                            field,
                            *field_span,
                        ) {
                            if let Some(actual) = actual {
                                if !expected.compatible_assignment(&actual) {
                                    self.add(
                                        "Type error",
                                        format!(
                                            "Cannot assign {} to field '{}.{}' declared as {}",
                                            actual, name, field, expected
                                        ),
                                        *field_span,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            Statement::Write { arguments, span: _ } => {
                for argument in arguments {
                    let _ = self.expression(argument, scopes, function_name);
                }
            }
            Statement::IfStatement {
                condition,
                then_body,
                else_body,
                span,
            } => {
                if let Some(actual) = self.expression(condition, scopes, function_name) {
                    if actual != SemanticType::Boolean {
                        self.add(
                            "Type error",
                            format!("Si condition must evaluate to booleen, found {}", actual),
                            *span,
                        );
                    }
                }
                self.statements(then_body, scopes, function_name);
                self.statements(else_body, scopes, function_name);
            }
            Statement::Selection {
                selector,
                cases,
                else_body,
                ..
            } => {
                let selector_type = self.expression(selector, scopes, function_name);
                if selector_type.as_ref().is_some_and(|ty| {
                    matches!(
                        ty,
                        SemanticType::Array(_)
                            | SemanticType::Struct(_)
                            | SemanticType::TextFile
                            | SemanticType::BinaryFile(_)
                    )
                }) {
                    self.add(
                        "Type error",
                        "Selon selector must be a scalar value".into(),
                        selector.span(),
                    );
                }
                let mut labels: Vec<(Expression, crate::lexer::Span)> = Vec::new();
                for case in cases {
                    for value in &case.values {
                        if let Some(actual) = self.expression(value, scopes, function_name) {
                            if let Some(expected) = &selector_type {
                                if expected != &actual {
                                    self.add("Type error", format!("Selon case value type {} is incompatible with selector type {}", actual, expected), value.span());
                                }
                            }
                        }
                        if labels.iter().any(|(prior, _)| prior == value) {
                            self.add(
                                "Semantic error",
                                "Duplicate Selon case value".into(),
                                value.span(),
                            );
                        }
                        labels.push((value.clone(), value.span()));
                    }
                    self.statements(&case.body, scopes, function_name);
                }
                self.statements(else_body, scopes, function_name);
            }
            Statement::TryCatch {
                try_body,
                catch_body,
                finally_body,
                ..
            } => {
                self.statements(try_body, scopes, function_name);
                if let Some(body) = catch_body {
                    self.statements(body, scopes, function_name);
                }
                if let Some(body) = finally_body {
                    self.statements(body, scopes, function_name);
                }
            }
            Statement::ForStatement {
                variable,
                start,
                end,
                step,
                body,
                span,
            } => {
                if self.is_constant(scopes, variable) {
                    self.add(
                        "Semantic error",
                        format!(
                            "Constant '{}' cannot be used as a Pour loop variable",
                            variable
                        ),
                        *span,
                    );
                }
                if let Some(actual) = self.variable(scopes, variable) {
                    if actual != SemanticType::Integer {
                        self.add(
                            "Type error",
                            format!(
                                "Pour loop variable '{}' must be entier, found {}",
                                variable, actual
                            ),
                            *span,
                        );
                    }
                } else {
                    self.add(
                        "Semantic error",
                        format!("Undefined loop variable '{}'", variable),
                        *span,
                    );
                }
                for boundary in [start, end].into_iter().chain(step.iter()) {
                    if let Some(actual) = self.expression(boundary, scopes, function_name) {
                        if actual != SemanticType::Integer {
                            self.add(
                                "Type error",
                                format!("Pour boundary must evaluate to entier, found {}", actual),
                                boundary.span(),
                            );
                        }
                    }
                }
                self.statements(body, scopes, function_name);
            }
            Statement::WhileStatement {
                condition,
                body,
                span,
            } => {
                if let Some(actual) = self.expression(condition, scopes, function_name) {
                    if actual != SemanticType::Boolean {
                        self.add(
                            "Type error",
                            format!(
                                "TantQue condition must evaluate to booleen, found {}",
                                actual
                            ),
                            *span,
                        );
                    }
                }
                self.statements(body, scopes, function_name);
            }
            Statement::RepeatUntilStatement {
                body,
                condition,
                span,
            } => {
                self.statements(body, scopes, function_name);
                if let Some(actual) = self.expression(condition, scopes, function_name) {
                    if actual != SemanticType::Boolean {
                        self.add(
                            "Type error",
                            format!(
                                "Jusqua condition must evaluate to booleen, found {}",
                                actual
                            ),
                            *span,
                        );
                    }
                }
            }
            Statement::Input { target, span } => {
                let target_name = match target {
                    AssignmentTarget::Variable(n)
                    | AssignmentTarget::ArrayElement { name: n, .. }
                    | AssignmentTarget::StructField { name: n, .. }
                    | AssignmentTarget::ArrayElementField { name: n, .. } => n,
                };
                if self.is_constant(scopes, target_name) {
                    self.add(
                        "Semantic error",
                        format!("Cannot read input into constant '{}'", target_name),
                        *span,
                    );
                }
                let expression = match target {
                    AssignmentTarget::Variable(name) => Expression::Variable {
                        name: name.clone(),
                        span: *span,
                    },
                    AssignmentTarget::ArrayElement {
                        name,
                        indexes,
                        span,
                    } => Expression::ArrayAccess {
                        name: name.clone(),
                        indexes: indexes.clone(),
                        span: *span,
                    },
                    AssignmentTarget::StructField { name, field, span } => {
                        Expression::StructField {
                            name: name.clone(),
                            field: field.clone(),
                            span: *span,
                        }
                    }
                    AssignmentTarget::ArrayElementField {
                        name,
                        indexes,
                        field,
                        span,
                    } => Expression::ArrayElementField {
                        name: name.clone(),
                        indexes: indexes.clone(),
                        field: field.clone(),
                        span: *span,
                    },
                };
                if let Some(ty) = self.expression(&expression, scopes, function_name) {
                    if !matches!(
                        ty,
                        SemanticType::Integer
                            | SemanticType::Real
                            | SemanticType::String
                            | SemanticType::Boolean
                            | SemanticType::Character
                    ) {
                        self.add(
                            "Type error",
                            "Lire destination must have a readable simple type".to_string(),
                            *span,
                        );
                    }
                }
            }
            Statement::ProcedureCall {
                name,
                arguments,
                span,
            } => {
                let Some(procedure) = self.procedures.get(name).cloned() else {
                    if crate::builtins::is_builtin(name) {
                        if crate::builtins::is_mutating_call(name, arguments.len())
                            && !self.functions.contains_key(name)
                        {
                            self.check_mutating_builtin_statement(
                                name,
                                arguments,
                                scopes,
                                function_name,
                                *span,
                            );
                        } else {
                            self.call_expression(name, arguments, scopes, function_name, *span);
                        }
                    } else if let Some(signature) = self
                        .native_signatures
                        .get(&name.to_ascii_lowercase())
                        .cloned()
                    {
                        self.native_call(
                            &signature,
                            arguments,
                            scopes,
                            function_name,
                            *span,
                            false,
                        );
                    } else {
                        self.add(
                            "Semantic error",
                            format!("Undefined procedure '{}'", name),
                            *span,
                        );
                    }
                    return;
                };
                let types: Vec<Option<SemanticType>> = arguments
                    .iter()
                    .map(|argument| self.expression(argument, scopes, function_name))
                    .collect();
                if arguments.len() != procedure.parameters.len() {
                    self.add(
                        "Type error",
                        format!(
                            "Procedure '{}' expects {} arguments, but {} were provided",
                            name,
                            procedure.parameters.len(),
                            arguments.len()
                        ),
                        *span,
                    );
                }
                for (index, parameter) in procedure.parameters.iter().enumerate() {
                    if parameter.by_reference && arguments.get(index).is_some_and(|arg| {
                        !is_mutable_lvalue(arg)
                            || matches!(arg, Expression::Variable { name: n, .. } if self.is_constant(scopes, n))
                    }) {
                        self.add(
                            "Semantic error",
                            if arguments.get(index).is_some_and(|arg| matches!(arg, Expression::Variable { name: n, .. } if self.is_constant(scopes, n))) { format!("Constant cannot be passed to var parameter of '{}'", name) } else { format!("Argument {} for '{}' must be a mutable lvalue for var parameter", index + 1, name) },
                            arguments[index].span(),
                        );
                    }
                    if let Some(actual) = types.get(index).and_then(|value| value.clone()) {
                        let expected = SemanticType::from(&parameter.type_name);
                        if !expected.compatible_assignment(&actual) {
                            self.add(
                                "Type error",
                                format!(
                                    "Argument {} for '{}' expects {}, found {}",
                                    index + 1,
                                    name,
                                    expected,
                                    actual
                                ),
                                arguments[index].span(),
                            );
                        }
                    }
                }
            }
            Statement::OpenFile { name, mode, span } => {
                if let Some(type_name) = self.variable(scopes, name) {
                    if !matches!(
                        type_name,
                        SemanticType::TextFile | SemanticType::BinaryFile(_)
                    ) {
                        self.add(
                            "Type error",
                            format!("Ouvrir requires a file variable, found {}", type_name),
                            *span,
                        );
                    }
                    if !matches!(mode, 'W' | 'L' | 'A') {
                        self.add(
                            "Semantic error",
                            format!("Invalid Ouvrir mode '{}'", mode),
                            *span,
                        );
                    }
                } else {
                    self.add(
                        "Semantic error",
                        format!("Undefined file variable '{}'", name),
                        *span,
                    );
                }
            }
            Statement::CloseFile { name, span } => {
                if let Some(type_name) = self.variable(scopes, name) {
                    if !matches!(
                        type_name,
                        SemanticType::TextFile | SemanticType::BinaryFile(_)
                    ) {
                        self.add(
                            "Type error",
                            format!("Fermer requires a file variable, found {}", type_name),
                            *span,
                        );
                    }
                } else {
                    self.add(
                        "Semantic error",
                        format!("Undefined file variable '{}'", name),
                        *span,
                    );
                }
            }
            Statement::ReadFile {
                name,
                destination,
                line: _,
                span,
            } => {
                let file_type = self.variable(scopes, name);
                let destination_type = self.variable(scopes, destination);
                match file_type {
                    Some(SemanticType::TextFile) => {
                        if destination_type != Some(SemanticType::String) {
                            self.add(
                                "Type error",
                                format!("Text file read destination must be chaine"),
                                *span,
                            );
                        }
                    }
                    Some(SemanticType::BinaryFile(record_type)) => {
                        if destination_type != Some(SemanticType::Struct(record_type.clone())) {
                            self.add("Type error", format!("Binary file read destination must be compatible with structure {}", record_type), *span);
                        }
                    }
                    Some(actual) => self.add(
                        "Type error",
                        format!("Read operation requires a file variable, found {}", actual),
                        *span,
                    ),
                    None => self.add(
                        "Semantic error",
                        format!("Undefined file variable '{}'", name),
                        *span,
                    ),
                }
            }
            Statement::WriteFile { name, source, span } => {
                let file_type = self.variable(scopes, name);
                let source_type = self.expression(source, scopes, function_name);
                match (file_type, source_type) {
                    (Some(SemanticType::TextFile), Some(SemanticType::String)) => {}
                    (Some(SemanticType::TextFile), Some(actual)) => self.add(
                        "Type error",
                        format!("Text file write requires chaine, found {}", actual),
                        *span,
                    ),
                    (
                        Some(SemanticType::BinaryFile(record)),
                        Some(SemanticType::Struct(actual)),
                    ) if record.eq_ignore_ascii_case(&actual) => {}
                    (Some(SemanticType::BinaryFile(record)), Some(actual)) => self.add(
                        "Type error",
                        format!(
                            "Binary file '{}' requires structure {}, found {}",
                            name, record, actual
                        ),
                        *span,
                    ),
                    (Some(actual), _) => self.add(
                        "Type error",
                        format!("Write operation requires a file variable, found {}", actual),
                        *span,
                    ),
                    (None, _) => self.add(
                        "Semantic error",
                        format!("Undefined file variable '{}'", name),
                        *span,
                    ),
                }
            }
        }
    }
}

pub fn analyze(program: &Program) -> Vec<Diagnostic> {
    analyze_with_native_signatures(program, &[])
}

/// Analyze a program while recognizing registered host-provided function signatures.
/// Native signatures are runtime metadata only; ordinary `analyze` remains unchanged.
pub fn analyze_with_native_signatures(
    program: &Program,
    native_signatures: &[crate::interpreter::NativeSignature],
) -> Vec<Diagnostic> {
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.native_signatures = native_signatures
        .iter()
        .cloned()
        .map(|signature| (signature.name.to_ascii_lowercase(), signature))
        .collect();
    for import in &program.imports {
        analyzer.add(
            "Import error",
            format!(
                "Importer '{}' requires path-aware module loading before analysis",
                import.path
            ),
            import.span,
        );
    }
    for declaration in &program.type_declarations {
        let key = declaration.name.to_ascii_lowercase();
        if analyzer.array_types.contains_key(&key) || analyzer.struct_types.contains_key(&key) {
            analyzer.add(
                "Semantic error",
                format!("Duplicate type declaration '{}'", declaration.name),
                declaration.span,
            );
        } else {
            analyzer
                .array_types
                .insert(key, declaration.array_type.clone());
        }
    }
    for declaration in &program.struct_declarations {
        let fields = declaration
            .fields
            .iter()
            .map(|field| (field.name.clone(), field.type_name.clone(), field.span))
            .collect();
        let key = declaration.name.to_ascii_lowercase();
        if analyzer.struct_types.contains_key(&key) || analyzer.array_types.contains_key(&key) {
            analyzer.add(
                "Semantic error",
                format!("Duplicate type declaration '{}'", declaration.name),
                declaration.span,
            );
        } else {
            analyzer.struct_types.insert(key, fields);
        }
    }
    let mut global = Scope {
        variables: HashMap::new(),
        constants: HashSet::new(),
    };
    for constant in &program.constants {
        if global.variables.contains_key(&constant.name)
            || global.constants.contains(&constant.name)
        {
            analyzer.add(
                "Semantic error",
                format!("Duplicate declaration '{}'", constant.name),
                constant.span,
            );
            continue;
        }
        let scopes = vec![global.clone()];
        if let Some(ty) = analyzer.expression(&constant.value, &scopes, None) {
            if matches!(
                ty,
                SemanticType::Array(_)
                    | SemanticType::Struct(_)
                    | SemanticType::TextFile
                    | SemanticType::BinaryFile(_)
            ) {
                analyzer.add(
                    "Type error",
                    "Constants must have scalar values".into(),
                    constant.span,
                );
            } else {
                global.constants.insert(constant.name.clone());
                global
                    .variables
                    .insert(constant.name.clone(), (ty, constant.span));
            }
        }
    }
    for declaration in &program.variables {
        for name in &declaration.names {
            if global.variables.contains_key(&name.name) || global.constants.contains(&name.name) {
                analyzer.add(
                    "Semantic error",
                    format!("Duplicate variable declaration '{}'", name.name),
                    name.span,
                );
            } else {
                global.variables.insert(
                    name.name.clone(),
                    (SemanticType::from(&declaration.type_name), name.span),
                );
            }
        }
    }
    analyzer.global = global.clone();
    for procedure in &program.procedures {
        if analyzer.procedures.contains_key(&procedure.name) {
            analyzer.add(
                "Semantic error",
                format!("Duplicate procedure declaration '{}'", procedure.name),
                procedure.span,
            );
        } else {
            analyzer
                .procedures
                .insert(procedure.name.clone(), procedure.clone());
        }
    }
    for function in &program.functions {
        if analyzer.functions.contains_key(&function.name)
            || analyzer.procedures.contains_key(&function.name)
        {
            analyzer.add(
                "Semantic error",
                format!("Duplicate function declaration '{}'", function.name),
                function.span,
            );
        } else {
            analyzer
                .functions
                .insert(function.name.clone(), function.clone());
        }
    }
    for procedure in &program.procedures {
        let mut scope = Scope {
            variables: HashMap::new(),
            constants: HashSet::new(),
        };
        for parameter in &procedure.parameters {
            if scope.variables.contains_key(&parameter.name) {
                analyzer.add(
                    "Semantic error",
                    format!("Duplicate parameter name '{}'", parameter.name),
                    parameter.span,
                );
            } else {
                scope.variables.insert(
                    parameter.name.clone(),
                    (SemanticType::from(&parameter.type_name), parameter.span),
                );
            }
        }
        for local in &procedure.local_variables {
            for name in &local.names {
                analyzer.declare_variable(
                    std::slice::from_mut(&mut scope),
                    &name.name,
                    &local.type_name,
                    name.span,
                );
            }
        }
        let mut scopes = vec![global.clone(), scope];
        analyzer.statements(&procedure.body, &mut scopes, None);
    }
    for function in &program.functions {
        let mut scope = Scope {
            variables: HashMap::new(),
            constants: HashSet::new(),
        };
        for parameter in &function.parameters {
            if scope.variables.contains_key(&parameter.name) {
                analyzer.add(
                    "Semantic error",
                    format!("Duplicate parameter name '{}'", parameter.name),
                    parameter.span,
                );
            } else {
                scope.variables.insert(
                    parameter.name.clone(),
                    (SemanticType::from(&parameter.type_name), parameter.span),
                );
            }
        }
        for local in &function.local_variables {
            for name in &local.names {
                analyzer.declare_variable(
                    std::slice::from_mut(&mut scope),
                    &name.name,
                    &local.type_name,
                    name.span,
                );
            }
        }
        let mut scopes = vec![global.clone(), scope];
        analyzer.statements(&function.body, &mut scopes, Some(&function.name));
        if !function_assigns_return(function, &function.name) {
            analyzer.add(
                "Semantic error",
                format!(
                    "Function '{}' may finish without assigning a return value",
                    function.name
                ),
                function.span,
            );
        }
    }
    let mut scopes = vec![global];
    analyzer.statements(&program.statements, &mut scopes, None);
    analyzer.diagnostics
}

fn function_assigns_return(function: &crate::ast::FunctionDeclaration, name: &str) -> bool {
    statements_assign_return(&function.body, name)
}

fn statements_assign_return(statements: &[Statement], name: &str) -> bool {
    for statement in statements {
        match statement {
            Statement::Assignment {
                target: AssignmentTarget::Variable(target),
                ..
            } if target == name => return true,
            Statement::IfStatement {
                then_body,
                else_body,
                ..
            } => {
                if !else_body.is_empty() {
                    return statements_assign_return(then_body, name)
                        && statements_assign_return(else_body, name);
                }
            }
            Statement::Selection {
                cases, else_body, ..
            } => {
                if !else_body.is_empty()
                    && statements_assign_return(else_body, name)
                    && cases
                        .iter()
                        .all(|case| statements_assign_return(&case.body, name))
                {
                    return true;
                }
            }
            Statement::TryCatch {
                try_body,
                catch_body,
                ..
            } => {
                if statements_assign_return(try_body, name)
                    || catch_body
                        .as_ref()
                        .is_some_and(|body| statements_assign_return(body, name))
                {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn builtin_signature(
    name: &str,
) -> Option<(
    usize,
    usize,
    &'static [BuiltinArgument],
    Option<SemanticType>,
)> {
    use SemanticType::*;
    match name.to_ascii_lowercase().as_str() {
        "long" | "majus" | "minus" => Some((
            1,
            1,
            &[BuiltinArgument::String],
            match name.to_ascii_lowercase().as_str() {
                "long" => Some(Integer),
                "majus" => None,
                _ => Some(String),
            },
        )),
        "copy" => Some((
            3,
            3,
            &[
                BuiltinArgument::String,
                BuiltinArgument::Integer,
                BuiltinArgument::Integer,
            ],
            Some(String),
        )),
        "position" => Some((
            2,
            2,
            &[BuiltinArgument::String, BuiltinArgument::String],
            Some(Integer),
        )),
        "asc" | "ascii" => Some((1, 1, &[BuiltinArgument::CharacterOrString], Some(Integer))),
        "car" => Some((1, 1, &[BuiltinArgument::Integer], Some(Character))),
        "succ" | "pred" => Some((1, 1, &[BuiltinArgument::Character], Some(Character))),
        "abs" => Some((1, 1, &[BuiltinArgument::Numeric], None)),
        "racine" => Some((1, 1, &[BuiltinArgument::Numeric], Some(Real))),
        "arrondi" | "entier" => Some((1, 1, &[BuiltinArgument::Real], Some(Integer))),
        "convch" => Some((1, 1, &[BuiltinArgument::StringConvertible], Some(String))),
        "min" | "max" | "modulo" => Some((
            2,
            2,
            &[BuiltinArgument::Numeric, BuiltinArgument::Numeric],
            None,
        )),
        "plancher" | "plafond" | "tronc" => {
            Some((1, 1, &[BuiltinArgument::Numeric], Some(Integer)))
        }
        "frac" => Some((1, 1, &[BuiltinArgument::Numeric], Some(Real))),
        "signe" => Some((1, 1, &[BuiltinArgument::Numeric], Some(Integer))),
        "pgcd" | "ppcm" => Some((
            2,
            2,
            &[BuiltinArgument::Integer, BuiltinArgument::Integer],
            Some(Integer),
        )),
        "sin" | "cos" | "tan" | "arcsin" | "arccos" | "arctan" | "ln" | "log" | "exp" => {
            Some((1, 1, &[BuiltinArgument::Numeric], Some(Real)))
        }
        "hypot" => Some((
            2,
            2,
            &[BuiltinArgument::Numeric, BuiltinArgument::Numeric],
            Some(Real),
        )),
        "pi" => Some((0, 0, &[], Some(Real))),
        "alea" => Some((
            2,
            2,
            &[BuiltinArgument::Integer, BuiltinArgument::Integer],
            Some(Integer),
        )),
        "taille" => Some((1, 1, &[BuiltinArgument::Array], Some(Integer))),
        "borneinf" | "bornesup" => Some((
            1,
            2,
            &[BuiltinArgument::Array, BuiltinArgument::Integer],
            Some(Integer),
        )),
        "somme" => Some((1, 1, &[BuiltinArgument::NumericArray], None)),
        "moyenne" => Some((1, 1, &[BuiltinArgument::NumericArray], Some(Real))),
        "minimum" | "maximum" => Some((1, 1, &[BuiltinArgument::ComparableArray], None)),
        "inverser" => Some((1, 1, &[BuiltinArgument::Array], None)),
        "trier" => Some((1, 1, &[BuiltinArgument::ComparableArray], None)),
        "trim" | "ltrim" | "rtrim" | "reverse" => {
            Some((1, 1, &[BuiltinArgument::String], Some(String)))
        }
        "startswith" | "endswith" | "contains" => Some((
            2,
            2,
            &[BuiltinArgument::String, BuiltinArgument::String],
            Some(Boolean),
        )),
        "replace" => Some((
            3,
            3,
            &[
                BuiltinArgument::String,
                BuiltinArgument::String,
                BuiltinArgument::String,
            ],
            Some(String),
        )),
        "repeat" => Some((
            2,
            2,
            &[BuiltinArgument::String, BuiltinArgument::Integer],
            Some(String),
        )),
        "compchaine" => Some((
            2,
            2,
            &[BuiltinArgument::String, BuiltinArgument::String],
            Some(Integer),
        )),
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum BuiltinArgument {
    String,
    Integer,
    Real,
    Character,
    CharacterOrString,
    Numeric,
    StringConvertible,
    Array,
    NumericArray,
    ComparableArray,
}

impl std::fmt::Display for BuiltinArgument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::String => f.write_str("chaine"),
            Self::Integer => f.write_str("entier"),
            Self::Real => f.write_str("reel"),
            Self::Character => f.write_str("caractere"),
            Self::CharacterOrString => f.write_str("chaine or caractere"),
            Self::Numeric => f.write_str("entier or reel"),
            Self::StringConvertible => f.write_str("entier, reel, or booleen"),
            Self::Array => f.write_str("tableau"),
            Self::NumericArray => f.write_str("numeric tableau"),
            Self::ComparableArray => f.write_str("tableau of comparable primitive values"),
        }
    }
}

fn builtin_type_matches(expected: BuiltinArgument, actual: SemanticType) -> bool {
    match expected {
        BuiltinArgument::String => {
            matches!(actual, SemanticType::String | SemanticType::Character)
        }
        BuiltinArgument::Integer => actual == SemanticType::Integer,
        BuiltinArgument::Real => {
            matches!(actual, SemanticType::Integer | SemanticType::Real)
        }
        BuiltinArgument::Character => actual == SemanticType::Character,
        BuiltinArgument::CharacterOrString => {
            matches!(actual, SemanticType::String | SemanticType::Character)
        }
        BuiltinArgument::Numeric => matches!(actual, SemanticType::Integer | SemanticType::Real),
        BuiltinArgument::StringConvertible => matches!(
            actual,
            SemanticType::Integer | SemanticType::Real | SemanticType::Boolean
        ),
        BuiltinArgument::Array => matches!(actual, SemanticType::Array(_)),
        BuiltinArgument::NumericArray => matches!(
            actual,
            SemanticType::Array(ArrayType {
                element_type: ArrayElementType::Simple(SimpleType::Integer | SimpleType::Real),
                ..
            })
        ),
        BuiltinArgument::ComparableArray => matches!(
            actual,
            SemanticType::Array(ArrayType {
                element_type: ArrayElementType::Simple(_),
                ..
            })
        ),
    }
}

fn builtin_result(name: &str, arguments: &[Option<SemanticType>]) -> Option<Option<SemanticType>> {
    let first = arguments.first()?.as_ref()?;
    let result = match name.to_ascii_lowercase().as_str() {
        "abs" => Some(first.clone()),
        "majus" => match first {
            SemanticType::String => Some(SemanticType::String),
            SemanticType::Character => Some(SemanticType::Character),
            _ => None,
        },
        "min" | "max" | "modulo" => {
            let second = arguments.get(1)?.as_ref()?;
            if matches!(first, SemanticType::Integer | SemanticType::Real)
                && matches!(second, SemanticType::Integer | SemanticType::Real)
            {
                Some(
                    if *first == SemanticType::Integer && *second == SemanticType::Integer {
                        SemanticType::Integer
                    } else {
                        SemanticType::Real
                    },
                )
            } else {
                return Some(None);
            }
        }
        "somme" => match first {
            SemanticType::Array(array) => match &array.element_type {
                ArrayElementType::Simple(SimpleType::Integer) => Some(SemanticType::Integer),
                ArrayElementType::Simple(SimpleType::Real) => Some(SemanticType::Real),
                _ => None,
            },
            _ => None,
        },
        "minimum" | "maximum" => match first {
            SemanticType::Array(array) => match &array.element_type {
                ArrayElementType::Simple(simple) => {
                    Some(SemanticType::from(&DeclaredType::Simple(*simple)))
                }
                ArrayElementType::Struct(_) => None,
            },
            _ => None,
        },
        "inverser" | "trier" => match first {
            SemanticType::Array(array) => Some(SemanticType::Array(array.clone())),
            _ => None,
        },
        _ => return None,
    };
    Some(result)
}
