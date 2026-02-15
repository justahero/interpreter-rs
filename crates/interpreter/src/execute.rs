use ci_parser::Statement;

use crate::{Environment, RuntimeError, evaluate::Evaluate};

/// Trait to execute statements.
pub trait Execute {
    /// Executes a statemnt, does not produce a value.
    fn execute(self, environment: &mut Environment) -> Result<(), RuntimeError>;
}

impl Execute for Statement {
    fn execute(self, environment: &mut Environment) -> Result<(), RuntimeError> {
        match self {
            Statement::Print(expr) => {
                println!("{}", expr.inner.evaluate(environment)?);
            }
            Statement::Expression(expr) => {
                expr.inner.evaluate(environment)?;
            }
            Statement::VarDeclaration(variable, expr) => {
                let value = match expr {
                    Some(expr) => Some(expr.inner.evaluate(environment)?),
                    None => None,
                };
                environment.define(variable.inner, value);
            }
            Statement::Block(_statements) => {
                unimplemented!()
            }
        }
        Ok(())
    }
}
