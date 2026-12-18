#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimpleType {
    Integer,
    Real,
    String,
    Boolean,
    Character,
}

impl std::fmt::Display for SimpleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Integer => "entier",
            Self::Real => "reel",
            Self::String => "chaine",
            Self::Boolean => "booleen",
            Self::Character => "caractere",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclaredType {
    Simple(SimpleType),
    Array(ArrayType),
    Struct(String),
    TextFile,
    BinaryFile(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArrayElementType {
    Simple(SimpleType),
    Struct(String),
}

impl std::fmt::Display for ArrayElementType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Simple(simple) => simple.fmt(f),
            Self::Struct(name) => f.write_str(name),
        }
    }
}

impl ArrayElementType {
    pub fn declared_type(&self) -> DeclaredType {
        match self {
            Self::Simple(simple) => DeclaredType::Simple(*simple),
            Self::Struct(name) => DeclaredType::Struct(name.clone()),
        }
    }

    pub fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Simple(expected), Self::Simple(actual)) => expected == actual,
            (Self::Struct(expected), Self::Struct(actual)) => expected.eq_ignore_ascii_case(actual),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayType {
    pub dimensions: Vec<(i64, i64)>,
    pub element_type: ArrayElementType,
}

impl ArrayType {
    pub fn matches(&self, other: &Self) -> bool {
        self.dimensions == other.dimensions && self.element_type.matches(&other.element_type)
    }

    pub fn is_assignment_compatible_with(&self, other: &Self) -> bool {
        self.element_type.matches(&other.element_type)
            && self.dimensions.len() == other.dimensions.len()
            && self.dimensions.iter().zip(&other.dimensions).all(
                |((lower, upper), (other_lower, other_upper))| {
                    let length = upper
                        .checked_sub(*lower)
                        .and_then(|value| value.checked_add(1));
                    let other_length = other_upper
                        .checked_sub(*other_lower)
                        .and_then(|value| value.checked_add(1));
                    length.is_some() && length == other_length
                },
            )
    }
}

impl SimpleType {
    pub fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "entier" => Some(Self::Integer),
            "reel" => Some(Self::Real),
            "chaine" => Some(Self::String),
            "booleen" => Some(Self::Boolean),
            "caractere" => Some(Self::Character),
            _ => None,
        }
    }
}
