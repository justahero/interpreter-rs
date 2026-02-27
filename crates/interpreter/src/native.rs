use std::{cell::RefCell, rc::Rc, time::UNIX_EPOCH};

use crate::{Environment, LoxCallable, RuntimeError, Value};

/// Clock function to return current time in seconds
#[derive(Debug, Clone)]
pub struct Clock {}

impl LoxCallable for Clock {
    fn arity(&self) -> usize {
        0
    }

    fn call(
        &self,
        _arguments: &[Value],
        _environment: Rc<RefCell<Environment>>,
    ) -> Result<Value, RuntimeError> {
        let current_time = std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| RuntimeError::Error(e.to_string()))?;
        Ok(Value::Number(current_time.as_secs_f64()))
    }
}

impl std::fmt::Display for Clock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<native fn>")
    }
}

impl Clock {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}
