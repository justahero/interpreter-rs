use std::time::UNIX_EPOCH;

use crate::{CallableError, LoxCallable, RuntimeError, Value};

/// Clock function to return current time in seconds
#[derive(Debug, Clone)]
pub struct Clock {}

impl LoxCallable for Clock {
    fn arity(&self) -> usize {
        0
    }

    fn call(&self, arguments: &[Value]) -> Result<Value, RuntimeError> {
        if arguments.len() != self.arity() {
            return Err(RuntimeError::CallableError(CallableError::ArityMismatch(
                self.arity(),
                arguments.len(),
            )));
        }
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
