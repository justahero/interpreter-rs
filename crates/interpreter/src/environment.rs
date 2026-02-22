use std::{cell::RefCell, collections::HashMap, rc::Rc};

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

/// Data structure to hold variables.
#[derive(Debug)]
pub struct Environment {
    /// The parent enclosing environment if set.
    pub enclosing: Option<Rc<RefCell<Environment>>>,
    /// Holds all variable bindings.
    pub variables: RefCell<HashMap<String, Option<Value>>>,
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
            variables: RefCell::new(variables),
        }
    }

    /// Creates an Environment with enclosing environment.
    pub fn local(enclosing: Rc<RefCell<Environment>>) -> Self {
        Self {
            enclosing: Some(enclosing),
            variables: RefCell::new(HashMap::new()),
        }
    }

    /// Defines a new or overwrites an existing variable.
    pub fn define<T: ToString>(&self, name: T, value: Option<Value>) {
        let key = name.to_string();
        self.variables.borrow_mut().insert(key, value);
    }

    /// Assign a value to variable by name.
    pub fn assign<T: ToString>(&self, name: T, value: Value) -> Result<(), EnvironmentError> {
        let mut variables = self.variables.borrow_mut();
        let key = name.to_string();

        if variables.contains_key(&key) {
            variables.entry(key).and_modify(|e| *e = Some(value));
            return Ok(());
        }

        match self.enclosing.as_ref() {
            Some(enclosing) => return enclosing.borrow_mut().assign(name, value),
            None => Err(EnvironmentError::new(key)),
        }
    }

    /// Returns the variable value by name or checks the enclosing environment
    ///
    /// If a variable is uninitialized return `nil`.
    pub fn get(&self, name: &str) -> Result<Value, EnvironmentError> {
        if let Some(variable) = self.variables.borrow().get(name) {
            return Ok(variable.clone().unwrap_or(Value::Nil));
        }

        match &self.enclosing {
            Some(enclosing) => enclosing.borrow().get(name),
            None => Err(EnvironmentError::new(name.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use crate::{Environment, Value, environment::EnvironmentError};

    #[test]
    fn define_and_get_variables() {
        let environment = Environment::global();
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
        let environment = Environment::global();
        environment.define("hello", None);
        assert!(matches!(environment.get("hello"), Ok(Value::Nil)));
    }

    #[test]
    fn assign_variable_in_enclosing_environment() {
        let globals = Environment::global();
        globals.define("test", Some(Value::Nil));
        let locals = Environment::local(Rc::new(RefCell::new(globals)));
        assert!(locals.assign("test", Value::Bool(false)).is_ok());
    }

    #[test]
    fn get_variable_from_enclosing_environment() {
        let globals = Environment::global();
        globals.define("test", Some(Value::Bool(true)));
        let locals = Environment::local(Rc::new(RefCell::new(globals)));
        locals.define("hello", None);
        assert!(matches!(locals.get("test"), Ok(Value::Bool(true))));
    }
}
