use ci_parser::{BinaryOp, Span, Spanned};

use crate::Value;

#[derive(Debug, thiserror::Error)]
#[error("Type mismatch, expected: {}, found: {}", expected, value.type_name())]
pub struct TypeMismatchError {
    /// The error span.
    pub span: Span,
    /// The expected type string,
    pub expected: String,
    /// The found value.
    pub value: Value,
}

impl TypeMismatchError {
    pub fn new(span: Span, expected: &str, value: Value) -> Self {
        Self {
            span,
            expected: expected.to_string(),
            value,
        }
    }
}

/// TODO: check how to pass `Spanned<Value>` here.
#[derive(Debug, thiserror::Error)]
#[error("Binary operation '{}' between different types", op)]
pub struct BinaryOpMismatchError {
    /// The binary operator.
    pub op: BinaryOp,
    /// The evaluated left side value
    pub left: Spanned<Value>,
    /// The evaluated right side value
    pub right: Spanned<Value>,
}

impl BinaryOpMismatchError {
    pub fn new(left: Spanned<Value>, op: BinaryOp, right: Spanned<Value>) -> Self {
        Self { op, left, right }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error("{0}")]
    TypeMismatch(#[from] TypeMismatchError),
    #[error("{0}")]
    BinaryOpMismatch(#[from] BinaryOpMismatchError),
    #[error("Undefined variable '{0}'.")]
    UndefinedVariable(String),
    #[error("Trying to uninitialized variable '{0}'")]
    UninitializedVariable(String),
    #[error("Unknown error occurred")]
    Unknown,
}
