use std::{
    collections::HashMap,
    sync::{Arc, PoisonError, RwLock},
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
    pub enclosing: Option<Arc<RwLock<Self>>>,
    /// Holds all variable bindings.
    pub variables: HashMap<String, Option<Value>>,
}

impl Environment {
    pub fn global() -> Self {
        let mut variables = HashMap::new();
        variables.insert(
            "clock".to_string(),
            Some(Value::Callable(Box::new(Clock::new()))),
        );

        Self {
            enclosing: None,
            variables,
        }
    }

    /// Creates an Environment with enclosing environment.
    pub fn local(enclosing: Arc<RwLock<Environment>>) -> Self {
        Self {
            enclosing: Some(enclosing),
            variables: HashMap::new(),
        }
    }

    /// Defines a new or overwrites an existing variable.
    pub fn define<T: ToString>(&mut self, name: T, value: Option<Value>) {
        let key = name.to_string();
        self.variables.insert(key, value);
    }

    /// Assign a value to variable by name.
    pub fn assign<T: ToString>(&mut self, name: T, value: Value) -> Result<(), EnvironmentError> {
        let key = name.to_string();

        if self.variables.contains_key(&key) {
            self.variables.entry(key).and_modify(|e| *e = Some(value));
            return Ok(());
        }

        match self.enclosing.as_deref() {
            Some(enclosing) => return enclosing.write()?.assign(name, value),
            None => Err(EnvironmentError::new(key)),
        }
    }

    /// Returns the variable value by name or checks the enclosing environment
    ///
    /// If a variable is uninitialized return `nil`.
    pub fn get(&self, name: &str) -> Result<Value, EnvironmentError> {
        if let Some(variable) = self.variables.get(name) {
            return Ok(variable.clone().unwrap_or(Value::Nil));
        }

        match self.enclosing.as_deref() {
            Some(enclosing) => enclosing.read()?.get(name),
            None => Err(EnvironmentError::new(name.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, RwLock};

    use crate::{Environment, Value, environment::EnvironmentError};

    #[test]
    fn define_and_get_variables() {
        let mut environment = Environment::global();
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
        let mut environment = Environment::global();
        environment.define("hello", None);
        assert!(matches!(environment.get("hello"), Ok(Value::Nil)));
    }

    #[test]
    fn assign_variable_in_enclosing_environment() {
        let mut globals = Environment::global();
        globals.define("test", Some(Value::Nil));
        let mut locals = Environment::local(Arc::new(RwLock::new(globals)));
        assert!(locals.assign("test", Value::Bool(false)).is_ok());
    }

    #[test]
    fn get_variable_from_enclosing_environment() {
        let mut globals = Environment::global();
        globals.define("test", Some(Value::Bool(true)));
        let mut locals = Environment::local(Arc::new(RwLock::new(globals)));
        locals.define("hello", None);
        assert!(matches!(locals.get("test"), Ok(Value::Bool(true))));
    }
}
