mod evaluate;
mod interpreter;

use ci_parser::ParserError;
pub use interpreter::Interpreter;

#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error("Failed to parse input: {0:?}")]
    ParserError(Vec<ParserError>),
}

impl RuntimeError {}

impl From<Vec<ParserError>> for RuntimeError {
    fn from(errors: Vec<ParserError>) -> Self {
        Self::ParserError(errors)
    }
}

/// Represents a Value for evaluating literals / primary inputs.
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
    /// In Lox
    pub fn is_truthy(&self) -> bool {
        true
    }
}

pub trait Evaluate {
    /// Evaluate an expression to a Value.
    fn evaluate(self) -> Result<Value, RuntimeError>;
}

#[cfg(test)]
mod tests {
    use ci_parser::LoxParser;

    use crate::{Interpreter, RuntimeError, Value};

    /// Helper function to scan, parse and evaluate input string.
    fn evaluate_source(input: &str) -> Result<Value, RuntimeError> {
        Interpreter::new(LoxParser::scan(input)).evaluate()
    }

    #[test]
    fn test_value_is_truthy() {
        assert!(!Value::Nil.is_truthy());
    }
}
