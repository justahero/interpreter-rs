use ci_parser::{BinaryExpr, BinaryOp, Expr, GroupExpr, Literal, UnaryExpr, UnaryOp};

use crate::{RuntimeError, Value};

/// Trait expressions implement to evaluate to a [`Value`].
pub trait Evaluate {
    /// Evaluate an expression to a Value.
    fn evaluate(self) -> Result<Value, RuntimeError>;
}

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
            Expr::Binary(binary) => binary.evaluate(),
            Expr::Unary(expr) => expr.evaluate(),
            Expr::Variable(_variable) => todo!(),
            Expr::Group(group) => group.evaluate(),
            Expr::Error(_) => unreachable!(),
        }
    }
}

/// Evaluates a group expression, an expression surrounded by parentheses.
impl Evaluate for GroupExpr {
    fn evaluate(self) -> Result<Value, RuntimeError> {
        let GroupExpr { expr } = self;
        expr.inner.evaluate()
    }
}

/// Evaluates an unary expression
///
/// See https://craftinginterpreters.com/evaluating-expressions.html#evaluating-unary-expressions
impl Evaluate for UnaryExpr {
    fn evaluate(self) -> Result<Value, RuntimeError> {
        let UnaryExpr { op: _, right } = self;
        let value = right.inner.evaluate()?;
        match self.op {
            UnaryOp::Negate => match value {
                Value::Number(value) => Ok(Value::Number(-value)),
                _ => unimplemented!(), // _ => Err(RuntimeError::type_mismatch("number", &value)),
            },
            UnaryOp::Bang => Ok(Value::Bool(!value.is_truthy())),
        }
    }
}

/// Evaluates binary expressions
///
/// See https://craftinginterpreters.com/evaluating-expressions.html#evaluating-binary-operators
impl Evaluate for BinaryExpr {
    fn evaluate(self) -> Result<Value, RuntimeError> {
        let lhs = self.left.inner.evaluate()?;
        let rhs = self.right.inner.evaluate()?;

        let value = match (self.op, &lhs, &rhs) {
            (BinaryOp::Subtract, Value::Number(l), Value::Number(r)) => Value::Number(l - r),
            (BinaryOp::Add, Value::Number(l), Value::Number(r)) => Value::Number(l + r),
            (BinaryOp::Add, Value::String(l), Value::String(r)) => Value::String(format!("{l}{r}")),
            (BinaryOp::Div, Value::Number(_), Value::Number(0.0)) => {
                return Err(RuntimeError::DividedByZero);
            }
            (BinaryOp::Div, Value::Number(l), Value::Number(r)) => Value::Number(l / r),
            (BinaryOp::Mul, Value::Number(l), Value::Number(r)) => Value::Number(l * r),
            (BinaryOp::Greater, Value::Number(l), Value::Number(r)) => Value::Bool(l > r),
            (BinaryOp::GreaterEqual, Value::Number(l), Value::Number(r)) => Value::Bool(l >= r),
            (BinaryOp::Less, Value::Number(l), Value::Number(r)) => Value::Bool(l < r),
            (BinaryOp::LessEqual, Value::Number(l), Value::Number(r)) => Value::Bool(l <= r),
            _ => return Err(RuntimeError::BinaryOpMismatch(self.op, lhs, rhs)),
        };

        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use ci_parser::LoxParser;

    use crate::{Interpreter, RuntimeError, Value};

    /// Helper function to scan, parse and evaluate input string.
    fn evaluate(input: &str) -> Result<Value, RuntimeError> {
        let expr = LoxParser::scan(input)
            .parse()
            .expect("Failed to parse source");
        Interpreter::new(expr.inner).evaluate()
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
        assert!(matches!(evaluate("!true"), Ok(Value::Bool(false))));
    }

    #[test]
    fn evaluate_binary_expressions() -> anyhow::Result<()> {
        assert_eq!(evaluate("10 - 11")?, Value::Number(-1.0));
        assert_eq!(evaluate("1 + 2")?, Value::Number(3.0));
        assert_eq!(evaluate("4 / 2")?, Value::Number(2.0));
        assert_eq!(evaluate("5 * 5")?, Value::Number(25.0));
        assert_eq!(
            evaluate("\"hello \" + \"world\"")?,
            Value::string("hello world")
        );
        Ok(())
    }
}
