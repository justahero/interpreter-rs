use std::{cell::RefCell, rc::Rc};

use ci_parser::Statement;

use crate::{Environment, RuntimeError, evaluate::Evaluate};

/// Trait to execute statements.
pub trait Execute {
    /// Executes a statemnt, does not produce a value.
    fn execute(self, environment: Rc<RefCell<Environment>>) -> Result<(), RuntimeError>;
}

impl Execute for Statement {
    fn execute(self, environment: Rc<RefCell<Environment>>) -> Result<(), RuntimeError> {
        match self {
            Statement::Print(expr) => {
                println!("{}", expr.inner.evaluate(environment)?);
            }
            Statement::Expression(expr) => {
                expr.inner.evaluate(environment)?;
            }
            Statement::VarDeclaration(variable, expr) => {
                let value = match expr {
                    Some(expr) => Some(expr.inner.evaluate(environment.clone())?),
                    None => None,
                };
                environment.borrow().define(variable.inner, value);
            }
            Statement::Block(statements) => {
                let environment = Rc::new(RefCell::new(Environment::local(environment.clone())));
                for statement in statements {
                    statement.inner.execute(environment.clone())?
                }
            }
        }
        Ok(())
    }
}
