use std::sync::PoisonError;

use ci_parser::{BinaryOp, Expr, Spanned, Variable};

use crate::{Environment, Value, environment::EnvironmentError, resolver::ResolveError};

#[derive(Debug, thiserror::Error)]
#[error("Function expects {} arguments, {} were given.", expected, arguments.len())]
pub struct FunctionArgumentsError {
    /// The function name / identifier.
    pub callee: Spanned<Expr>,
    /// The list of arguments.
    pub arguments: Vec<Spanned<Expr>>,
    /// The number of expected arguments.
    pub expected: usize,
}

impl FunctionArgumentsError {
    pub fn new(callee: Spanned<Expr>, arguments: Vec<Spanned<Expr>>, expected: usize) -> Self {
        Self {
            callee,
            arguments,
            expected,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CallableError {
    /// The callable was not found, but expected
    #[error("Function '{}' not found.", _0.value)]
    NotFound(Spanned<Expr>),
    /// The provided arguments are different from arity
    #[error("{0}")]
    ArityMismatch(#[from] FunctionArgumentsError),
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
    #[error("Environment error: {}", _0)]
    EnvironmentError(#[from] EnvironmentError),
    #[error("This is not an error")]
    ReturnValue(Value),
    #[error("{0}")]
    CallableError(#[from] CallableError),
    #[error("{0}")]
    ResolveError(#[from] ResolveError),
    #[error("{0}")]
    TypeMismatch(#[from] TypeMismatchError),
    #[error("{0}")]
    BinaryOpMismatch(#[from] BinaryOpMismatchError),
    #[error("Undefined identifier {}", _0.value)]
    UndefinedIdent(Spanned<Variable>),
    #[error("Undefined property '{}'", _0)]
    UndefinedProperty(String),
    #[error("Unknown error occurred")]
    Unknown,
    /// Generic error, try to use specific errors.
    #[error("{0}")]
    Error(String),
}

impl From<FunctionArgumentsError> for RuntimeError {
    fn from(error: FunctionArgumentsError) -> Self {
        RuntimeError::CallableError(CallableError::ArityMismatch(error))
    }
}

impl From<PoisonError<std::sync::MutexGuard<'_, Environment>>> for RuntimeError {
    fn from(_error: PoisonError<std::sync::MutexGuard<'_, Environment>>) -> Self {
        RuntimeError::Error("Failed to access environment".to_string())
    }
}
