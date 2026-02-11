use ci_parser::{Expr, GroupExpr, Literal, UnaryExpr, UnaryOp};

use crate::{Evaluate, RuntimeError, Value};

/// Evaluates literal expressions into concrete values
///
/// See https://craftinginterpreters.com/evaluating-expressions.html#evaluating-literals
impl Evaluate for Literal {
    fn evaluate(self) -> Result<Value, RuntimeError> {
        match self {
            Literal::Nil => Ok(Value::Nil),
            Literal::True => Ok(Value::Bool(true)),
            Literal::False => Ok(Value::Bool(false)),
            Literal::Number(number) => Ok(Value::Number(number)),
            Literal::String(string) => Ok(Value::String(string)),
        }
    }
}

impl Evaluate for Expr {
    fn evaluate(self) -> Result<Value, RuntimeError> {
        match self {
            Expr::Literal(literal) => literal.evaluate(),
            Expr::Binary(_binary_expr) => todo!(),
            Expr::Unary(expr) => expr.evaluate(),
            Expr::Variable(_variable) => todo!(),
            Expr::Group(_group_expr) => todo!(),
            Expr::Error(_) => unreachable!(),
        }
    }
}

/// Evaluates a group expression, an expression surrounded by parentheses.
impl Evaluate for GroupExpr {
    fn evaluate(self) -> Result<Value, RuntimeError> {
        self.expr.evaluate()
    }
}

/// Evaluates an unary expression
///
/// See https://craftinginterpreters.com/evaluating-expressions.html#evaluating-unary-expressions
impl Evaluate for UnaryExpr {
    fn evaluate(self) -> Result<Value, RuntimeError> {
        let value = self.right.evaluate()?;
        match self.op {
            UnaryOp::Minus => match value {
                Value::Number(value) => Ok(Value::Number(-value)),
                _ => Err(RuntimeError::type_mismatch("number", &value)),
            },
            UnaryOp::Bang => Ok(Value::Bool(!value.is_truthy())),
        }
    }
}

#[cfg(test)]
mod tests {
    use ci_parser::LoxParser;

    use crate::{Interpreter, RuntimeError, Value};

    /// Helper function to scan, parse and evaluate input string.
    fn evaluate(input: &str) -> Result<Value, RuntimeError> {
        Interpreter::new(LoxParser::scan(input)).evaluate()
    }

    #[test]
    fn evaluate_literals() {
        assert!(matches!(evaluate("nil"), Ok(Value::Nil)));
        assert!(matches!(evaluate("123"), Ok(Value::Number(123.0))));
        assert!(matches!(evaluate("true"), Ok(Value::Bool(true))));
        assert!(matches!(evaluate("false"), Ok(Value::Bool(false))));
        assert!(matches!(evaluate("\"hello\""), Ok(Value::String(_))));
    }

    #[test]
    fn evaluates_unary_expressions() {
        assert!(matches!(evaluate("-123"), Ok(Value::Number(-123.0))));
        // assert!(matches!(evaluate("!true"), Ok(Value::Bool(false))));
    }
}
