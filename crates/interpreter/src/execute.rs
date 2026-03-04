use std::sync::{Arc, Mutex};

use ci_parser::{ForLoopStmt, Spanned, Statement};

use crate::{
    Environment, Interpreter, RuntimeError, Value, evaluate::Evaluate, function::LoxFunction,
};

/// Trait to execute statements.
pub trait Execute {
    /// Executes a statemnt.
    fn execute(&self, interpreter: &mut Interpreter) -> Result<Value, RuntimeError>;
}

impl Execute for Statement {
    fn execute(&self, interpreter: &mut Interpreter) -> Result<Value, RuntimeError> {
        match self {
            Statement::Dummy => {}
            Statement::Print(expr) => {
                println!("{}", expr.evaluate(interpreter)?);
            }
            Statement::Return(expr) => {
                // Using the same mechanism as implemented in Crafting Interpreters, the `Err` type
                // wraps the return type and is hopefully caught inside a function call.
                if let Some(expr) = expr {
                    return Err(RuntimeError::ReturnValue(expr.evaluate(interpreter)?));
                }
            }
            Statement::Expression(expr) => {
                expr.evaluate(interpreter)?;
            }
            Statement::VarDeclaration {
                variable,
                initializer,
            } => {
                let value = match initializer {
                    Some(expr) => Some(expr.evaluate(interpreter)?),
                    None => None,
                };
                interpreter
                    .environment()
                    .lock()?
                    .define(&variable.value, value);
            }
            Statement::Block(statements) => {
                let enclosing = interpreter.environment().clone();
                interpreter
                    .push_environment(Arc::new(Mutex::new(Environment::new_local(enclosing))));
                for statement in statements {
                    statement.value.execute(interpreter)?;
                }
            }
            Statement::If {
                condition,
                then_,
                else_,
            } => {
                let conditional = condition.evaluate(interpreter)?;
                if conditional.is_truthy() {
                    then_.value.execute(interpreter)?;
                } else if let Some(else_) = else_ {
                    else_.value.execute(interpreter)?;
                }
            }
            Statement::While { condition, body } => {
                while condition.evaluate(interpreter)?.is_truthy() {
                    body.value.execute(interpreter)?;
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
                init.value.execute(interpreter)?;
                while let Some(cond) = conditional
                    && cond.evaluate(interpreter)?.is_truthy()
                {
                    statement.value.execute(interpreter)?;
                    if let Some(increment) = increment {
                        increment.evaluate(interpreter)?;
                    }
                }
            }
            Statement::FunDeclaration(ident, parameters, block) => {
                let name = Spanned::new(ident.to_string(), ident.span.clone());
                let parameters = parameters.to_vec();
                let block = block.as_ref().clone();

                let function = Box::new(LoxFunction::new(
                    name,
                    parameters,
                    block,
                    interpreter.environment().lock()?.clone(),
                ));
                interpreter
                    .environment()
                    .lock()?
                    .define(ident.to_string(), Some(Value::callable(function)));
            }
        }
        Ok(Value::Nil)
    }
}
