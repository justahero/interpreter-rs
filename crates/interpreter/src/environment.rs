use std::{collections::HashMap, rc::Rc};

use crate::{RuntimeError, Value};

/// Data structure to hold variables.
#[derive(Debug)]
pub struct Environment {
    /// The parent enclosing environment if set.
    pub enclosing: Option<Rc<Environment>>,
    /// Holds all variable bindings.
    pub variables: HashMap<String, Option<Value>>,
}

impl Environment {
    pub fn global() -> Self {
        Self {
            enclosing: None,
            variables: HashMap::new(),
        }
    }

    /// Creates an Environment with enclosing environment.
    pub fn local(enclosing: Rc<Environment>) -> Self {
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
    pub fn assign<T: ToString>(&mut self, name: T, value: Value) -> Result<(), RuntimeError> {
        let key = name.to_string();
        if !self.variables.contains_key(&key) {
            return Err(RuntimeError::UndefinedVariable(key));
        }

        self.variables.entry(key).and_modify(|e| *e = Some(value));
        Ok(())
    }

    /// Returns the variable value by name or checks the enclosing environment
    ///
    /// If a variable is uninitialized return `nil`.
    pub fn get(&self, name: &str) -> Result<Value, RuntimeError> {
        if let Some(variable) = self.variables.get(name) {
            return Ok(variable.clone().unwrap_or(Value::Nil));
        }

        match &self.enclosing {
            Some(enclosing) => enclosing.get(name),
            None => Err(RuntimeError::UndefinedVariable(name.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::{Environment, RuntimeError, Value};

    #[test]
    fn define_and_get_variables() {
        let mut environment = Environment::global();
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
        let mut environment = Environment::global();
        environment.define("hello", None);

        assert!(matches!(environment.get("hello"), Ok(Value::Nil)));
    }

    #[test]
    fn get_variable_from_enclosing_environment() {
        let mut globals = Environment::global();
        globals.define("test", Some(Value::Bool(true)));
        let mut locals = Environment::local(Rc::new(globals));
        locals.define("hello", None);
        assert!(matches!(locals.get("test"), Ok(Value::Bool(true))));
    }
}
