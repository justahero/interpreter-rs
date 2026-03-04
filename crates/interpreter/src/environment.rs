use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use crate::{Value, native::Clock};

#[derive(Debug, thiserror::Error)]
#[error("Error with variable '{0}'", name)]
pub struct EnvironmentError {
    pub name: String,
}

impl EnvironmentError {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}

impl<T> From<PoisonError<T>> for EnvironmentError {
    fn from(error: PoisonError<T>) -> Self {
        EnvironmentError::new(error.to_string())
    }
}

/// Data structure to hold variables.
#[derive(Debug, Clone)]
pub struct Environment {
    /// The parent enclosing environment if set.
    pub enclosing: Option<Arc<Mutex<Self>>>,
    /// Holds all variable bindings.
    pub values: HashMap<String, Option<Value>>,
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

impl Environment {
    pub fn new() -> Self {
        let mut values = HashMap::new();
        values.insert(
            "clock".to_string(),
            Some(Value::Callable(Box::new(Clock::new()))),
        );

        Self {
            enclosing: None,
            values,
        }
    }

    /// Creates an Environment with enclosing environment.
    pub fn new_local(enclosing: Arc<Mutex<Environment>>) -> Self {
        Self {
            enclosing: Some(enclosing),
            values: HashMap::new(),
        }
    }

    /// Defines a new or overwrites an existing variable.
    pub fn define<T: ToString>(&mut self, name: T, value: Option<Value>) {
        let key = name.to_string();
        self.values.insert(key, value);
    }

    /// Assign a value to variable by name.
    ///
    /// Walks to enclosing environment until variable by name is found.
    pub fn assign(&mut self, name: &str, value: Value) -> Result<(), EnvironmentError> {
        let key = name.to_string();

        if self.values.contains_key(&key) {
            self.values.entry(key).and_modify(|e| *e = Some(value));
            return Ok(());
        }

        match self.enclosing.as_deref() {
            Some(enclosing) => return enclosing.lock()?.assign(name, value),
            None => Err(EnvironmentError::new(key)),
        }
    }

    /// Returns the variable value by name or checks the enclosing environment
    ///
    /// If a variable is uninitialized return `nil`.
    pub fn get(&self, name: &str) -> Result<Value, EnvironmentError> {
        if let Some(variable) = self.values.get(name) {
            return Ok(variable.clone().unwrap_or(Value::Nil));
        }

        match self.enclosing.as_deref() {
            Some(enclosing) => enclosing.lock()?.get(name),
            None => Err(EnvironmentError::new(name.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use crate::{Environment, Value, environment::EnvironmentError};

    #[test]
    fn define_and_get_variables() {
        let mut environment = Environment::new();
        environment.define("hello", Some(Value::Bool(true)));
        environment.define("world", Some(Value::Number(1.0)));

        assert!(environment.get("hello").is_ok());
        assert!(matches!(
            environment.get("unknown"),
            Err(EnvironmentError { .. })
        ));
    }

    #[test]
    fn get_uninitialized_variable() {
        let mut environment = Environment::new();
        environment.define("hello", None);
        assert!(matches!(environment.get("hello"), Ok(Value::Nil)));
    }

    #[test]
    fn assign_variable_in_enclosing_environment() {
        let mut globals = Environment::new();
        globals.define("test", Some(Value::Nil));
        let mut locals = Environment::new_local(Arc::new(Mutex::new(globals)));
        assert!(locals.assign("test", Value::Bool(false)).is_ok());
    }

    #[test]
    fn get_variable_from_enclosing_environment() {
        let mut globals = Environment::new();
        globals.define("test", Some(Value::Bool(true)));
        let mut locals = Environment::new_local(Arc::new(Mutex::new(globals)));
        locals.define("hello", None);
        assert!(matches!(locals.get("test"), Ok(Value::Bool(true))));
    }
}
