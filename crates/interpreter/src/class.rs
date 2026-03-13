use std::collections::HashMap;

use crate::{LoxCallable, LoxFunction, RuntimeError, Value};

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

    /// Returns the value of the field or the method by name
    ///
    /// NOTE: a field can shadow a method.
    pub fn get(&self, name: &str) -> Result<Value, RuntimeError> {
        if let Some(value) = self.fields.get(name) {
            return Ok(value.clone());
        }

        match self.klass.find_method(name) {
            Some(method) => {
                let method = method.bind(self);
                Ok(Value::callable(Box::new(method)))
            }
            None => Err(RuntimeError::UndefinedProperty(name.to_string())),
        }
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
    /// The set of all methods
    pub methods: HashMap<String, LoxFunction>,
}

impl LoxClass {
    pub fn new(name: &str, methods: HashMap<String, LoxFunction>) -> Self {
        Self {
            name: name.to_string(),
            methods,
        }
    }

    /// Returns the method by name or `None` if not found.
    pub fn find_method(&self, name: &str) -> Option<&LoxFunction> {
        self.methods.get(name)
    }
}

impl std::fmt::Display for LoxClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<class {}>", self.name)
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
