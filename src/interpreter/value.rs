use crate::types::SimpleType;
use crate::types::{ArrayElementType, ArrayType};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Integer(i64),
    Real(f64),
    String(String),
    Boolean(bool),
    Character(char),
    Array(ArrayValue),
    Struct(StructValue),
    TextFile(String),
    BinaryFile(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructValue {
    pub type_name: String,
    pub fields: HashMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrayValue {
    pub array_type: ArrayType,
    pub elements: Vec<Option<Value>>,
}

impl ArrayValue {
    pub fn new(array_type: ArrayType) -> Self {
        let size = array_type
            .dimensions
            .iter()
            .try_fold(1i64, |size, (lower, upper)| {
                upper
                    .checked_sub(*lower)
                    .and_then(|length| length.checked_add(1))
                    .and_then(|length| size.checked_mul(length))
            })
            .unwrap_or(0);
        let elements = (0..size.max(0))
            .map(|_| match &array_type.element_type {
                ArrayElementType::Struct(type_name) => Some(Value::Struct(StructValue {
                    type_name: type_name.clone(),
                    fields: HashMap::new(),
                })),
                ArrayElementType::Simple(_) => None,
            })
            .collect();
        Self {
            array_type,
            elements,
        }
    }

    pub fn rebind_to(&mut self, array_type: &ArrayType) -> bool {
        if !array_type.is_assignment_compatible_with(&self.array_type) {
            return false;
        }
        self.array_type = array_type.clone();
        true
    }

    pub fn flat_index(&self, indexes: &[i64]) -> Option<usize> {
        if indexes.len() != self.array_type.dimensions.len() {
            return None;
        }
        let mut flat = 0usize;
        for (index, (lower, upper)) in indexes.iter().zip(self.array_type.dimensions.iter()) {
            if index < lower || index > upper {
                return None;
            }
            flat = flat * (upper - lower + 1) as usize + (*index - lower) as usize;
        }
        Some(flat)
    }
}

impl Value {
    pub(crate) fn coerce_to_simple_type(self, expected: SimpleType) -> Self {
        match (expected, self) {
            (SimpleType::Real, Self::Integer(value)) => Self::Real(value as f64),
            (SimpleType::String, Self::Character(value)) => Self::String(value.to_string()),
            (_, value) => value,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Integer(_) => "entier",
            Self::Real(_) => "reel",
            Self::String(_) => "chaine",
            Self::Boolean(_) => "booleen",
            Self::Character(_) => "caractere",
            Self::Array(_) => "tableau",
            Self::Struct(_) => "struct",
            Self::TextFile(_) => "Fichier texte",
            Self::BinaryFile(_) => "Fichier binaire",
        }
    }

    pub fn matches_simple_type(&self, expected: SimpleType) -> bool {
        matches!(
            (expected, self),
            (SimpleType::Integer, Self::Integer(_))
                | (SimpleType::Real, Self::Real(_))
                | (SimpleType::Real, Self::Integer(_))
                | (SimpleType::String, Self::String(_))
                | (SimpleType::String, Self::Character(_))
                | (SimpleType::Boolean, Self::Boolean(_))
                | (SimpleType::Character, Self::Character(_))
        )
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(value) => write!(f, "{}", value),
            Self::Real(value) => write!(f, "{}", value),
            Self::String(value) => write!(f, "{}", value),
            Self::Boolean(value) => write!(f, "{}", if *value { "vrai" } else { "faux" }),
            Self::Character(value) => write!(f, "{}", value),
            Self::Array(_) => write!(f, "[tableau]"),
            Self::Struct(_) => write!(f, "[struct]"),
            Self::TextFile(_) => write!(f, "[Fichier texte]"),
            Self::BinaryFile(_) => write!(f, "[Fichier binaire]"),
        }
    }
}
