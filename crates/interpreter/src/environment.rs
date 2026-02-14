use std::collections::HashMap;

use crate::{RuntimeError, Value};

/// Data structure to hold variables.
#[derive(Debug)]
pub struct Environment {
    /// Holds all variable bindings.
    pub variables: HashMap<String, Value>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    /// Defines a new or overwrites an existing variable.
    pub fn define<T: ToString>(&mut self, name: T, value: Value) -> Option<Value> {
        let key = name.to_string();
        self.variables.insert(key, value)
    }

    /// Returns the variable value by name
    pub fn get(&self, name: &str) -> Result<Value, RuntimeError> {
        todo!("")
    }
}

#[cfg(test)]
mod tests {
    use crate::{Environment, Value};

    #[test]
    fn get_variable() {
        let mut environment = Environment::new();
        environment.define("hello", Value::Bool(true));
        environment.define("world", Value::Number(1.0));

        assert!(environment.get("hello").is_ok());
        assert!(environment.get("unknown").is_err());
    }
}
