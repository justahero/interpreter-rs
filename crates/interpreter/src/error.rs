use ci_parser::{BinaryOp, Spanned, Variable};

use crate::{Value, environment::VariableError};

#[derive(Debug, thiserror::Error)]
pub enum CallableError {
    /// The callable was not found, but expected
    #[error("Callable function '{}' not found.", _0.value)]
    NotFound(Spanned<Variable>),
}

#[derive(Debug, thiserror::Error)]
#[error("Type mismatch, expected: {}, found: {}", expected, value.type_name())]
pub struct TypeMismatchError {
    /// The expected type string,
    pub expected: String,
    /// The found value with span information.
    pub value: Spanned<Value>,
}

impl TypeMismatchError {
    pub fn new(expected: &str, value: Spanned<Value>) -> Self {
        Self {
            expected: expected.to_string(),
            value,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Binary operation '{}' with incompatible types", op)]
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
    CallableError(#[from] CallableError),
    #[error("{0}")]
    TypeMismatch(#[from] TypeMismatchError),
    #[error("{0}")]
    BinaryOpMismatch(#[from] BinaryOpMismatchError),
    #[error("Variable error: {0}.")]
    VariableError(#[from] VariableError),
    #[error("Unknown error occurred")]
    Unknown,
    /// Generic error, try to use specific errors.
    #[error("{0}")]
    Error(String),
}
