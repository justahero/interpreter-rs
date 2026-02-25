use std::{cell::RefCell, rc::Rc};

use ci_parser::{ForLoopStmt, Spanned, Statement};

use crate::{Environment, RuntimeError, Value, evaluate::Evaluate, function::LoxFunction};

/// Trait to execute statements.
pub trait Execute {
    /// Executes a statemnt, does not produce a value.
    fn execute(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError>;
}

impl Execute for Statement {
    fn execute(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        match self {
            Statement::Dummy => {}
            Statement::Print(expr) => {
                println!("{}", expr.inner.evaluate(environment)?);
            }
            Statement::Return(expr) => {
                // Using the same mechanism as implemented in Crafting Interpreters, the `Err` type
                // wraps the return type and is hopefully caught inside a function call.
                if let Some(expr) = expr {
                    return Err(RuntimeError::ReturnValue(expr.inner.evaluate(environment)?));
                }
            }
            Statement::Expression(expr) => {
                expr.inner.evaluate(environment)?;
            }
            Statement::VarDeclaration(variable, expr) => {
                let value = match expr {
                    Some(expr) => Some(expr.inner.evaluate(environment.clone())?),
                    None => None,
                };
                environment.borrow().define(&variable.inner, value);
            }
            Statement::Block(statements) => {
                let environment = Rc::new(RefCell::new(Environment::local(environment.clone())));
                for statement in statements {
                    statement.inner.execute(environment.clone())?;
                }
            }
            Statement::If(conditional, then_, else_) => {
                let conditional = conditional.inner.evaluate(environment.clone())?;
                if conditional.is_truthy() {
                    then_.inner.execute(environment.clone())?;
                } else if let Some(else_) = else_ {
                    else_.inner.execute(environment.clone())?;
                }
            }
            Statement::While(conditional, statement) => {
                while conditional.inner.evaluate(environment.clone())?.is_truthy() {
                    statement.inner.execute(environment.clone())?;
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
                init.inner.execute(environment.clone())?;
                while let Some(cond) = conditional
                    && cond.inner.evaluate(environment.clone())?.is_truthy()
                {
                    statement.inner.execute(environment.clone())?;
                    if let Some(increment) = increment {
                        increment.inner.evaluate(environment.clone())?;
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

                let function = Box::new(LoxFunction::new(name, parameters, block));
                environment
                    .borrow()
                    .define(ident.inner.to_string(), Some(Value::callable(function)));
            }
        }
        Ok(Value::Nil)
    }
}
