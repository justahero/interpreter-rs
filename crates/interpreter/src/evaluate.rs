use std::{cell::RefCell, rc::Rc};

use ci_parser::{
    AssignmentExpr, BinaryExpr, BinaryOp, Expr, FnCallExpr, GroupExpr, Literal, LogicalExpr,
    LogicalOp, Spanned, UnaryExpr, UnaryOp,
};

use crate::{
    Environment, Value,
    error::{
        BinaryOpMismatchError, CallableError, FunctionArgumentsError, RuntimeError,
        TypeMismatchError,
    },
};

/// Trait expressions implement to evaluate to a [`Value`].
pub trait Evaluate {
    /// Evaluate an expression to a Value.
    fn evaluate(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError>;
}

/// Evaluates literal expressions into concrete values
///
/// See https://craftinginterpreters.com/evaluating-expressions.html#evaluating-literals
impl Evaluate for Literal {
    fn evaluate(&self, _environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        match self {
            Literal::Nil => Ok(Value::Nil),
            Literal::True => Ok(Value::Bool(true)),
            Literal::False => Ok(Value::Bool(false)),
            Literal::Number(number) => Ok(Value::Number(*number)),
            Literal::String(string) => Ok(Value::String(string.clone())),
        }
    }
}

impl Evaluate for Expr {
    fn evaluate(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        match self {
            Expr::Literal(literal) => literal.evaluate(environment),
            Expr::Binary(binary) => binary.evaluate(environment),
            Expr::Unary(expr) => expr.evaluate(environment),
            Expr::Logical(expr) => expr.evaluate(environment),
            Expr::Variable(variable) => environment
                .borrow()
                .get(&variable.to_string())
                .map_err(|_| RuntimeError::UndefinedIdent(variable.clone().into())),
            Expr::Group(group) => group.evaluate(environment),
            Expr::Assignment(assignment) => assignment.evaluate(environment),
            Expr::FnCall(call) => call.evaluate(environment),
            Expr::Error(_) => unreachable!(),
        }
    }
}

/// Evaluates a group expression, an expression surrounded by parentheses.
impl Evaluate for GroupExpr {
    fn evaluate(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        let GroupExpr { expr } = self;
        expr.inner.evaluate(environment)
    }
}

/// Evaluates an unary expression
///
/// See https://craftinginterpreters.com/evaluating-expressions.html#evaluating-unary-expressions
impl Evaluate for UnaryExpr {
    fn evaluate(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        let UnaryExpr { op: _, right } = self;
        let value = right.inner.evaluate(environment)?;
        match self.op {
            UnaryOp::Negate => match value {
                Value::Number(value) => Ok(Value::Number(-value)),
                _ => Err(TypeMismatchError::new(
                    "Number",
                    Spanned::new(value, right.span.into_range()),
                )
                .into()),
            },
            UnaryOp::Bang => Ok(Value::Bool(!value.is_truthy())),
        }
    }
}

/// Evaluates binary expressions
///
/// See https://craftinginterpreters.com/evaluating-expressions.html#evaluating-binary-operators
impl Evaluate for BinaryExpr {
    fn evaluate(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        let Self { left, right, op } = self;

        let lhs = left.inner.evaluate(environment.clone())?;
        let rhs = right.inner.evaluate(environment)?;

        let value = match (op, &lhs, &rhs) {
            (BinaryOp::Subtract, Value::Number(l), Value::Number(r)) => Value::Number(l - r),
            (BinaryOp::Add, Value::Number(l), Value::Number(r)) => Value::Number(l + r),
            (BinaryOp::Add, Value::String(l), Value::String(r)) => Value::String(format!("{l}{r}")),
            (BinaryOp::Div, Value::Number(_), Value::Number(0.0)) => {
                return Err(RuntimeError::Unknown);
            }
            (BinaryOp::Div, Value::Number(l), Value::Number(r)) => Value::Number(l / r),
            (BinaryOp::Mul, Value::Number(l), Value::Number(r)) => Value::Number(l * r),
            (BinaryOp::Greater, Value::Number(l), Value::Number(r)) => Value::Bool(l > r),
            (BinaryOp::GreaterEqual, Value::Number(l), Value::Number(r)) => Value::Bool(l >= r),
            (BinaryOp::EqualEqual, Value::Number(l), Value::Number(r)) => Value::Bool(l == r),
            (BinaryOp::BangEqual, Value::Number(l), Value::Number(r)) => Value::Bool(l != r),
            (BinaryOp::Less, Value::Number(l), Value::Number(r)) => Value::Bool(l < r),
            (BinaryOp::LessEqual, Value::Number(l), Value::Number(r)) => Value::Bool(l <= r),
            _ => {
                let lhs = Spanned::new(lhs, left.span.into_range());
                let rhs = Spanned::new(rhs, right.span.into_range());
                return Err(BinaryOpMismatchError::new(lhs, *op, rhs).into());
            }
        };

        Ok(value)
    }
}

impl Evaluate for LogicalExpr {
    fn evaluate(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        let Self { lhs, op, rhs } = self;
        let left = lhs.inner.evaluate(environment.clone())?;

        match op {
            LogicalOp::And if left.is_truthy() => Ok(left),
            LogicalOp::Or if !left.is_truthy() => Ok(left),
            _ => rhs.inner.evaluate(environment.clone()),
        }
    }
}

impl Evaluate for AssignmentExpr {
    fn evaluate(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        let Self { variable, rhs } = self;

        let value = rhs.inner.evaluate(environment.clone())?;
        environment
            .borrow()
            .assign(&variable.inner, value.clone())
            .map_err(|_| RuntimeError::UndefinedIdent(variable.clone().into()))?;
        Ok(value)
    }
}

/// Evaluates a function call.
///
/// The callee is evaluated first, then all the function arguments.
impl Evaluate for FnCallExpr {
    fn evaluate(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        let Self { callee, arguments } = self;

        match environment.borrow().get(&callee.to_string()) {
            Ok(Value::Callable(callable)) => {
                if callable.arity() != arguments.len() {
                    return Err(FunctionArgumentsError::new(
                        callee.clone().into(),
                        arguments
                            .iter()
                            .cloned()
                            .map(|arg| arg.into())
                            .collect::<Vec<_>>(),
                        callable.arity(),
                    ))?;
                }

                let arguments = arguments
                    .iter()
                    .map(|arg| arg.inner.evaluate(environment.clone()))
                    .collect::<Result<Vec<_>, _>>()?;

                match callable.call(&arguments, environment.clone()) {
                    Err(RuntimeError::ReturnValue(value)) => Ok(value),
                    x => x,
                }
            }
            _ => Err(CallableError::NotFound(callee.clone().into()).into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use ci_parser::LoxParser;

    use crate::{Environment, Value, error::RuntimeError, evaluate::Evaluate};

    /// Helper function to scan, parse and evaluate input string.
    fn evaluate(input: &str) -> Result<Value, RuntimeError> {
        let expr = LoxParser::scan(input)
            .parse()
            .expect("Failed to parse source");
        expr.value
            .evaluate(Rc::new(RefCell::new(Environment::global())))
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
        assert!(matches!(evaluate("10 - 11")?, Value::Number(-1.0)));
        assert!(matches!(evaluate("1 + 2")?, Value::Number(3.0)));
        assert!(matches!(evaluate("4 / 2")?, Value::Number(2.0)));
        assert!(matches!(evaluate("5 * 5")?, Value::Number(25.0)));
        assert!(
            evaluate("\"hello \" + \"world\"")?.is_equal(&Value::String("hello world".to_string()))
        );
        Ok(())
    }

    #[test]
    fn evaluate_comparisons() {
        assert!(matches!(evaluate("1 == 2"), Ok(Value::Bool(false))));
        assert!(matches!(evaluate("1 != 2"), Ok(Value::Bool(true))));
        assert!(matches!(evaluate("42 == 42"), Ok(Value::Bool(true))));
        assert!(matches!(evaluate("42 != 42"), Ok(Value::Bool(false))));
    }
}
