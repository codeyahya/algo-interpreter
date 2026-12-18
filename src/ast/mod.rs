use crate::lexer::Span;
use crate::types::DeclaredType;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub name: String,
    pub imports: Vec<ImportDeclaration>,
    pub constants: Vec<ConstantDeclaration>,
    pub type_declarations: Vec<ArrayTypeDeclaration>,
    pub struct_declarations: Vec<StructDeclaration>,
    pub variables: Vec<VariableDeclaration>,
    pub procedures: Vec<ProcedureDeclaration>,
    pub functions: Vec<FunctionDeclaration>,
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportDeclaration {
    pub path: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConstantDeclaration {
    pub name: String,
    pub value: Expression,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectionCase {
    pub values: Vec<Expression>,
    pub body: Vec<Statement>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub type_name: DeclaredType,
    pub by_reference: bool,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProcedureDeclaration {
    pub name: String,
    pub parameters: Vec<Parameter>,
    pub local_variables: Vec<VariableDeclaration>,
    pub body: Vec<Statement>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionDeclaration {
    pub name: String,
    pub parameters: Vec<Parameter>,
    pub return_type: DeclaredType,
    pub local_variables: Vec<VariableDeclaration>,
    pub body: Vec<Statement>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariableDeclaration {
    pub names: Vec<VariableName>,
    pub type_name: DeclaredType,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariableName {
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrayTypeDeclaration {
    pub name: String,
    pub array_type: crate::types::ArrayType,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructFieldDeclaration {
    pub name: String,
    pub type_name: DeclaredType,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructDeclaration {
    pub name: String,
    pub fields: Vec<StructFieldDeclaration>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignmentTarget {
    Variable(String),
    ArrayElement {
        name: String,
        indexes: Vec<Expression>,
        span: Span,
    },
    StructField {
        name: String,
        field: String,
        span: Span,
    },
    ArrayElementField {
        name: String,
        indexes: Vec<Expression>,
        field: String,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Assignment {
        target: AssignmentTarget,
        value: Expression,
        span: Span,
    },
    Write {
        arguments: Vec<Expression>,
        span: Span,
    },
    IfStatement {
        condition: Expression,
        then_body: Vec<Statement>,
        else_body: Vec<Statement>,
        span: Span,
    },
    Selection {
        selector: Expression,
        cases: Vec<SelectionCase>,
        else_body: Vec<Statement>,
        span: Span,
    },
    TryCatch {
        try_body: Vec<Statement>,
        catch_body: Option<Vec<Statement>>,
        finally_body: Option<Vec<Statement>>,
        span: Span,
    },
    ForStatement {
        variable: String,
        start: Expression,
        end: Expression,
        step: Option<Expression>,
        body: Vec<Statement>,
        span: Span,
    },
    WhileStatement {
        condition: Expression,
        body: Vec<Statement>,
        span: Span,
    },
    RepeatUntilStatement {
        body: Vec<Statement>,
        condition: Expression,
        span: Span,
    },
    Input {
        target: AssignmentTarget,
        span: Span,
    },
    ProcedureCall {
        name: String,
        arguments: Vec<Expression>,
        span: Span,
    },
    OpenFile {
        name: String,
        mode: char,
        span: Span,
    },
    CloseFile {
        name: String,
        span: Span,
    },
    ReadFile {
        name: String,
        destination: String,
        line: bool,
        span: Span,
    },
    WriteFile {
        name: String,
        source: Expression,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Integer(i64),
    Real(f64),
    String(String),
    Boolean(bool),
    Character(char),
    Variable {
        name: String,
        span: Span,
    },
    ArrayAccess {
        name: String,
        indexes: Vec<Expression>,
        span: Span,
    },
    StructField {
        name: String,
        field: String,
        span: Span,
    },
    ArrayElementField {
        name: String,
        indexes: Vec<Expression>,
        field: String,
        span: Span,
    },
    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
        span: Span,
    },
    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
        span: Span,
    },
    Call {
        name: String,
        arguments: Vec<Expression>,
        span: Span,
    },
    EOF {
        file: String,
        span: Span,
    },
}

impl Expression {
    pub fn span(&self) -> Span {
        match self {
            Self::Integer(_)
            | Self::Real(_)
            | Self::String(_)
            | Self::Boolean(_)
            | Self::Character(_) => Span::new(0, 0),
            Self::Variable { span, .. } => *span,
            Self::ArrayAccess { span, .. }
            | Self::StructField { span, .. }
            | Self::ArrayElementField { span, .. }
            | Self::Unary { span, .. }
            | Self::Binary { span, .. }
            | Self::EOF { span, .. }
            | Self::Call { span, .. } => *span,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Negate,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Power,
    Divide,
    IntegerDivide,
    Modulo,
    PercentModulo,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    And,
    Or,
}
