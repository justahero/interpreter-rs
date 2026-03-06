use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::PoisonError};

use crate::Value;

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
    pub enclosing: Option<Rc<RefCell<Self>>>,
    /// Holds all variable bindings.
    pub values: RefCell<HashMap<String, Option<Value>>>,
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

impl Environment {
    pub fn new() -> Self {
        Self {
            enclosing: None,
            values: RefCell::new(HashMap::new()),
        }
    }

    /// Creates an Environment with enclosing environment.
    pub fn local(enclosing: Rc<RefCell<Environment>>) -> Self {
        Self {
            enclosing: Some(enclosing),
            values: RefCell::new(HashMap::new()),
        }
    }

    /// Defines a new or overwrites an existing variable.
    ///
    /// TODO: handle any exceptions, e.g checking if the variable exists?
    pub fn define(&self, name: &str, value: Option<Value>) {
        self.values.borrow_mut().insert(name.to_string(), value);
    }

    /// Assign a value to variable by name.
    ///
    /// Walks to enclosing environment until variable by name is found.
    pub fn assign(&self, name: &str, value: Value) -> Result<(), EnvironmentError> {
        let key = name.to_string();

        if self.values.borrow().contains_key(&key) {
            self.values
                .borrow_mut()
                .entry(key)
                .and_modify(|e| *e = Some(value));
            return Ok(());
        }

        match self.enclosing.as_ref() {
            Some(enclosing) => return enclosing.borrow().assign(name, value),
            None => Err(EnvironmentError::new(key)),
        }
    }

    /// Returns the variable value by name or checks the enclosing environment
    ///
    /// If a variable is uninitialized return `nil`.
    pub fn get(&self, name: &str) -> Result<Value, EnvironmentError> {
        if let Some(value) = self.values.borrow().get(name) {
            return Ok(value.clone().unwrap_or(Value::Nil));
        }

        match self.enclosing.as_ref() {
            Some(enclosing) => enclosing.borrow().get(name),
            None => Err(EnvironmentError::new(name.to_string())),
        }
    }

    /// Returns the variable by finding the distance to the environment
    pub fn get_at(&self, distance: usize, name: &str) -> Result<Value, EnvironmentError> {
        let environment = self.ancestor(distance)?;

        if let Some(variable) = environment.borrow().values.borrow().get(name) {
            Ok(variable.clone().unwrap_or(Value::Nil))
        } else {
            Err(EnvironmentError::new(name.to_string()))
        }
    }

    fn ancestor(&self, distance: usize) -> Result<Rc<RefCell<Environment>>, EnvironmentError> {
        if distance == 0 {
            return Ok(Rc::new(RefCell::new(self.clone())));
        }

        if self.enclosing.is_none() {
            return Err(EnvironmentError::new(
                "No enclosing environment found".to_string(),
            ));
        }

        let binding = self
            .enclosing
            .clone()
            .ok_or_else(|| EnvironmentError::new("Failed to access environment".to_string()))?;

        let binding = binding.clone();
        binding.borrow().ancestor(distance - 1)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use crate::{Environment, Value, environment::EnvironmentError};

    #[test]
    fn define_and_get_variables() {
        let environment = Environment::new();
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
        let environment = Environment::new();
        environment.define("hello", None);
        assert!(matches!(environment.get("hello"), Ok(Value::Nil)));
    }

    #[test]
    fn assign_variable_in_enclosing_environment() {
        let globals = Environment::new();
        globals.define("test", Some(Value::Nil));
        let locals = Environment::local(Rc::new(RefCell::new(globals)));
        assert!(locals.assign("test", Value::Bool(false)).is_ok());
    }

    #[test]
    fn get_variable_from_enclosing_environment() {
        let globals = Environment::new();
        globals.define("test", Some(Value::Bool(true)));
        let locals = Environment::local(Rc::new(RefCell::new(globals)));
        locals.define("hello", None);
        assert!(matches!(locals.get("test"), Ok(Value::Bool(true))));
    }
}
