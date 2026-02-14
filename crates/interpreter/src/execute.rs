use ci_parser::Statement;

use crate::{RuntimeError, evaluate::Evaluate};

/// Trait to execute statements.
pub trait Execute {
    /// Executes a statemnt, does not produce a value.
    fn execute(self) -> Result<(), RuntimeError>;
}

impl Execute for Statement {
    fn execute(self) -> Result<(), RuntimeError> {
        match self {
            Statement::Print(expr) => {
                println!("{}", expr.inner.evaluate()?);
            }
            Statement::Expression(expr) => {
                expr.inner.evaluate()?;
            }
            Statement::VarDeclaration(_variable, _expr) => {
                unimplemented!()
            }
        }
        Ok(())
    }
}
