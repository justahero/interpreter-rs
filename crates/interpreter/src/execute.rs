use std::sync::{Arc, RwLock};

use ci_parser::{ForLoopStmt, Spanned, Statement};

use crate::{Environment, RuntimeError, Value, evaluate::Evaluate, function::LoxFunction};

/// Trait to execute statements.
pub trait Execute {
    /// Executes a statemnt, does not produce a value.
    fn execute(&self, environment: &mut Environment) -> Result<Value, RuntimeError>;
}

impl Execute for Statement {
    fn execute(&self, environment: &mut Environment) -> Result<Value, RuntimeError> {
        match self {
            Statement::Dummy => {}
            Statement::Print(expr) => {
                println!("{}", expr.value.evaluate(environment)?);
            }
            Statement::Return(expr) => {
                // Using the same mechanism as implemented in Crafting Interpreters, the `Err` type
                // wraps the return type and is hopefully caught inside a function call.
                if let Some(expr) = expr {
                    return Err(RuntimeError::ReturnValue(expr.value.evaluate(environment)?));
                }
            }
            Statement::Expression(expr) => {
                expr.inner.evaluate(environment)?;
            }
            Statement::VarDeclaration(variable, expr) => {
                let value = match expr {
                    Some(expr) => Some(expr.inner.evaluate(environment)?),
                    None => None,
                };
                environment.define(&variable.inner, value);
            }
            Statement::Block(statements) => {
                let mut environment =
                    Environment::local(Arc::new(RwLock::new(environment.clone())));
                for statement in statements {
                    statement.inner.execute(&mut environment)?;
                }
            }
            Statement::If(conditional, then_, else_) => {
                let conditional = conditional.inner.evaluate(environment)?;
                if conditional.is_truthy() {
                    then_.inner.execute(environment)?;
                } else if let Some(else_) = else_ {
                    else_.inner.execute(environment)?;
                }
            }
            Statement::While(conditional, statement) => {
                while conditional.inner.evaluate(environment)?.is_truthy() {
                    statement.inner.execute(environment)?;
                }
            }
            Statement::For(for_stmt) => {
                let ForLoopStmt {
                    init,
                    conditional,
                    increment,
                    statement,
                } = for_stmt.as_ref();

                // mimick the for loop using while
                init.inner.execute(environment)?;
                while let Some(cond) = conditional
                    && cond.inner.evaluate(environment)?.is_truthy()
                {
                    statement.inner.execute(environment)?;
                    if let Some(increment) = increment {
                        increment.inner.evaluate(environment)?;
                    }
                }
            }
            // TODO: pass in the current environment to the function as closure
            Statement::FunDeclaration(ident, parameters, block) => {
                let name = Spanned::new(ident.to_string(), ident.span.into());
                let parameters = parameters
                    .iter()
                    .map(|param| param.clone().into())
                    .collect::<Vec<_>>();
                let block = block.as_ref().clone().into();

                let function = Box::new(LoxFunction::new(
                    name,
                    parameters,
                    block,
                    Arc::new(RwLock::new(environment.clone())),
                ));
                environment.define(ident.inner.to_string(), Some(Value::callable(function)));
            }
        }
        Ok(Value::Nil)
    }
}
