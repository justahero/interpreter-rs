use std::collections::HashMap;

use crate::{LoxCallable, RuntimeError, Value};

/// Represents a single instance of a [`LoxClass`].
#[derive(Debug, Clone)]
pub struct LoxInstance {
    /// Reference to the associated class definition.
    pub klass: LoxClass,
    /// The set of instance fields
    pub fields: HashMap<String, Value>,
}

impl LoxInstance {
    pub fn new(klass: LoxClass) -> Self {
        Self {
            klass,
            fields: HashMap::new(),
        }
    }

    /// Returns the value of the field by name
    pub fn get(&self, name: &str) -> Result<Value, RuntimeError> {
        self.fields
            .get(name)
            .cloned()
            .ok_or_else(|| RuntimeError::UndefinedProperty(name.to_string()))
    }

    /// Sets a value to a field.
    pub fn set(&mut self, name: &str, value: Value) {
        self.fields.insert(name.to_string(), value);
    }
}

impl std::fmt::Display for LoxInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<instance of {}>", self.klass.name)
    }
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

/// This allows to construct a new instance by calling the class as function
///
/// For example: `class Bagel {}; Bagel();`
impl LoxCallable for LoxClass {
    /// The LoxCal
    fn arity(&self) -> usize {
        0
    }

    /// Creates a new instance.
    fn call(&self, _arguments: &[Value]) -> Result<Value, RuntimeError> {
        Ok(Value::Instance(Box::new(LoxInstance::new(self.clone()))))
    }
}
