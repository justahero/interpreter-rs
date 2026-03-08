mod environment;
mod error;
mod evaluate;
mod execute;
mod function;
mod interpreter;
mod native;
mod resolver;

use dyn_clone::DynClone;
pub use environment::Environment;
pub use error::{
    BinaryOpMismatchError, CallableError, FunctionArgumentsError, RuntimeError, TypeMismatchError,
};
pub use execute::Execute;
pub use function::LoxFunction;
pub use interpreter::Interpreter;
pub use native::Clock;
pub use resolver::{ResolveError, Resolver};

dyn_clone::clone_trait_object!(LoxCallable);

/// Trait to represent a callable type, e.g. function.
pub trait LoxCallable: std::fmt::Display + std::fmt::Debug + DynClone {
    /// Returns the arity of the function.
    fn arity(&self) -> usize;
    /// Call the function.
    fn call(&self, arguments: &[Value]) -> Result<Value, RuntimeError>;
}

#[derive(Debug, Clone)]
pub struct LoxClass {
    /// The name of the class
    pub name: String,
}

impl LoxClass {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl std::fmt::Display for LoxClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// Represents a Value for evaluating literals / primary inputs in Rust.
///
/// Covers all supported types in Lox.
#[derive(Debug, Clone)]
pub enum Value {
    /// A nil / null value.
    Nil,
    /// Boolean, either true or false
    Bool(bool),
    /// A number, floating point
    Number(f64),
    /// A string
    String(String),
    /// A callable function
    Callable(Box<dyn LoxCallable>),
    /// A class definition
    Class(Box<LoxClass>),
}

impl Value {
    pub fn type_name(&self) -> String {
        match self {
            Value::Nil => String::from("nil"),
            Value::Bool(_) => String::from("bool"),
            Value::Number(_) => String::from("number"),
            Value::String(_) => String::from("string"),
            Value::Callable(callable) => callable.to_string(),
            Value::Class(_) => String::from("class"),
        }
    }

    pub fn callable(function: Box<dyn LoxCallable>) -> Self {
        Self::Callable(function)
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
            Value::Callable(callable) => write!(f, "{callable}"),
            Value::Class(klass) => write!(f, "{klass}"),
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
