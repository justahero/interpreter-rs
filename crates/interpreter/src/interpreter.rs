use ci_parser::Expr;

use crate::{Evaluate, RuntimeError, Value};

#[derive(Debug)]
pub struct Interpreter {
    pub expr: Expr,
}

impl Interpreter {
    pub fn new(expr: Expr) -> Self {
        Self { expr }
    }

    /// Main entry point to start evaluation.
    pub fn evaluate(self) -> Result<Value, RuntimeError> {
        self.expr.evaluate()
    }
}

#[cfg(test)]
mod tests {}
