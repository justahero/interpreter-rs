use ci_parser::{Expr, UnaryExpr};

use crate::{Evaluate, RuntimeError, Value};

impl Evaluate for Expr {
    fn evaluate(self) -> Result<Value, RuntimeError> {
        todo!()
    }
}

/// Evaluates an unary expression
impl Evaluate for UnaryExpr {
    fn evaluate(self) -> Result<Value, RuntimeError> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn evaluates_unary_expressions() {
        // TODO:
    }
}
