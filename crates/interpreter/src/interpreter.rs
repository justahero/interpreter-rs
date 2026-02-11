use ci_parser::Expr;

use crate::{RuntimeError, Value, evaluate::Evaluate};

/// TODO: remove this type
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
