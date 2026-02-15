use std::collections::HashMap;

use crate::{RuntimeError, Value};

/// Data structure to hold variables.
#[derive(Debug)]
pub struct Environment {
    /// Holds all variable bindings.
    pub variables: HashMap<String, Option<Value>>,
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

impl Environment {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    /// Defines a new or overwrites an existing variable.
    pub fn define<T: ToString>(&mut self, name: T, value: Option<Value>) {
        let key = name.to_string();
        self.variables.insert(key, value);
    }

    /// Assign a value to variable by name.
    pub fn assign<T: ToString>(&mut self, name: T, value: Value) -> Result<(), RuntimeError> {
        let key = name.to_string();
        if !self.variables.contains_key(&key) {
            return Err(RuntimeError::UndefinedVariable(key));
        }

        self.variables.entry(key).and_modify(|e| *e = Some(value));
        Ok(())
    }

    /// Returns the variable value by name.
    ///
    /// If a variable is uninitialized return `nil`.
    pub fn get(&self, name: &str) -> Result<Value, RuntimeError> {
        let variable = self
            .variables
            .get(name)
            .ok_or_else(|| RuntimeError::UndefinedVariable(name.to_string()))?;

        Ok(variable.clone().unwrap_or(Value::Nil))
    }
}

#[cfg(test)]
mod tests {
    use crate::{Environment, RuntimeError, Value};

    #[test]
    fn define_and_get_variables() {
        let mut environment = Environment::new();
        environment.define("hello", Some(Value::Bool(true)));
        environment.define("world", Some(Value::Number(1.0)));

        assert!(environment.get("hello").is_ok());
        assert!(matches!(
            environment.get("unknown"),
            Err(RuntimeError::UndefinedVariable(_))
        ));
    }

    #[test]
    fn get_uninitialized_variable() {
        let mut environment = Environment::new();
        environment.define("hello", None);

        assert!(matches!(environment.get("hello"), Ok(Value::Nil)));
    }
}
