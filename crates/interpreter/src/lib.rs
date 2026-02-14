mod environment;
mod error;
mod evaluate;
mod execute;
mod interpreter;

use std::ops::Deref;

pub use environment::Environment;
pub use error::{BinaryOpMismatchError, RuntimeError};
pub use execute::Execute;
pub use interpreter::Interpreter;

/// Type alias to group type with span.
#[derive(Debug)]
pub struct Spanned<T: ToString> {
    pub value: T,
    pub span: std::ops::Range<usize>,
}

impl<T: ToString> Spanned<T> {
    pub fn new(value: T, span: std::ops::Range<usize>) -> Self {
        Self { value, span }
    }
}

impl<T: ToString> Deref for Spanned<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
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
    pub fn type_name(&self) -> String {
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
