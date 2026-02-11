mod evaluate;
mod interpreter;

use ci_parser::{BinaryOp, ParserError};
pub use interpreter::Interpreter;

/// TODO: add extra trait or method to generate a useful ariadne error report from this type.
#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error("Failed to parse input: {0:?}")]
    ParserError(Vec<ParserError>),
    #[error("Type mismatch, expected: {0}, found: {1}")]
    TypeMismatch(String, String),
    #[error("Binary operation '{0}' with incompaible values: {1} and {2}")]
    BinaryOpMismatch(BinaryOp, Value, Value),
}

impl RuntimeError {
    pub fn type_mismatch(expected: &str, found: &Value) -> Self {
        Self::TypeMismatch(expected.to_string(), found.r#type())
    }
}

impl From<Vec<ParserError>> for RuntimeError {
    fn from(errors: Vec<ParserError>) -> Self {
        Self::ParserError(errors)
    }
}

/// Represents a Value for evaluating literals / primary inputs in Rust.
///
/// Covers all supported types in Lox.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A nil / null value.
    Nil,
    /// Boolean, either true or false
    Bool(bool),
    /// A number, floating point
    Number(f64),
    /// A string
    String(String),
}

impl Value {
    pub fn r#type(&self) -> String {
        let s = match self {
            Value::Nil => "nil",
            Value::Bool(_) => "bool",
            Value::Number(_) => "number",
            Value::String(_) => "string",
        };
        s.to_string()
    }

    pub fn string(input: &str) -> Self {
        Self::String(input.to_string())
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Nil => write!(f, "nil"),
            Value::Bool(value) => write!(f, "{value}"),
            Value::Number(value) => write!(f, "{value}"),
            Value::String(string) => write!(f, "{string}"),
        }
    }
}

impl Value {
    /// In Lox the types `false` and `nil` are false, everything else is "truthy".
    pub fn is_truthy(&self) -> bool {
        !matches!(self, Value::Nil | Value::Bool(false))
    }

    /// In Lox equality can be tested with different types.
    pub fn is_equal(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Nil, Value::Nil) => true,
            (Value::Bool(l), Value::Bool(r)) => l == r,
            (Value::Number(l), Value::Number(r)) => l == r,
            (Value::String(l), Value::String(r)) => l.eq(r),
            _ => false,
        }
    }
}

/// Trait expressions implement to evaluate to a [`Value`].
pub trait Evaluate {
    /// Evaluate an expression to a Value.
    fn evaluate(self) -> Result<Value, RuntimeError>;
}

#[cfg(test)]
mod tests {
    use crate::Value;

    #[test]
    fn test_value_is_truthy() {
        assert!(!Value::Nil.is_truthy());
        assert!(!Value::Bool(false).is_truthy());
        assert!(Value::Bool(true).is_truthy());
        assert!(Value::Number(1.0).is_truthy());
        assert!(Value::String("hello".to_string()).is_truthy());
    }

    #[test]
    fn test_is_equal() {
        assert!(Value::Nil.is_equal(&Value::Nil));
        assert!(Value::Bool(true).is_equal(&Value::Bool(true)));
        assert!(!Value::Bool(true).is_equal(&Value::Bool(false)));
        assert!(Value::Number(1.0).is_equal(&Value::Number(1.0)));
        assert!(!Value::Number(1.0).is_equal(&Value::string("hello")));
    }
}
