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
                expr.value.evaluate(environment)?;
            }
            Statement::VarDeclaration {
                variable,
                initializer,
            } => {
                let value = match initializer {
                    Some(expr) => Some(expr.value.evaluate(environment)?),
                    None => None,
                };
                environment.define(&variable.value, value);
            }
            Statement::Block(statements) => {
                let mut environment =
                    Environment::local(Arc::new(RwLock::new(environment.clone())));
                for statement in statements {
                    statement.value.execute(&mut environment)?;
                }
            }
            Statement::If {
                condition,
                then_,
                else_,
            } => {
                let conditional = condition.value.evaluate(environment)?;
                if conditional.is_truthy() {
                    then_.value.execute(environment)?;
                } else if let Some(else_) = else_ {
                    else_.value.execute(environment)?;
                }
            }
            Statement::While { condition, body } => {
                while condition.value.evaluate(environment)?.is_truthy() {
                    body.value.execute(environment)?;
                }
            }
            Statement::For(for_stmt) => {
                let ForLoopStmt {
                    init,
                    condition: conditional,
                    increment,
                    statement,
                } = for_stmt.as_ref();

                // mimick the for loop using while
                init.value.execute(environment)?;
                while let Some(cond) = conditional
                    && cond.value.evaluate(environment)?.is_truthy()
                {
                    statement.value.execute(environment)?;
                    if let Some(increment) = increment {
                        increment.value.evaluate(environment)?;
                    }
                }
            }
            // TODO: pass in the current environment to the function as closure
            Statement::FunDeclaration(ident, parameters, block) => {
                let name = Spanned::new(ident.to_string(), ident.span.clone());
                let parameters = parameters.to_vec();
                let block = block.as_ref().clone();

                let function = Box::new(LoxFunction::new(
                    name,
                    parameters,
                    block,
                    Arc::new(RwLock::new(environment.clone())),
                ));
                environment.define(ident.to_string(), Some(Value::callable(function)));
            }
        }
        Ok(Value::Nil)
    }
}
