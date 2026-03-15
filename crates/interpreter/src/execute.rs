use std::{cell::RefCell, collections::HashMap, rc::Rc};

use ci_parser::{ForLoopStmt, Statement};

use crate::{
    Environment, LoxClass, RuntimeError, Value, evaluate::Evaluate, function::LoxFunction,
};

/// Trait to execute statements.
pub trait Execute {
    /// Executes a statemnt.
    fn execute(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError>;
}

impl Execute for Statement {
    fn execute(&self, environment: Rc<RefCell<Environment>>) -> Result<Value, RuntimeError> {
        match self {
            Statement::Dummy => {}
            Statement::Print(expr) => {
                println!("{}", expr.evaluate(environment)?);
            }
            Statement::Return(expr) => {
                // Using the same mechanism as implemented in Crafting Interpreters, the `Err` type
                // wraps the return type and is hopefully caught inside a function call.
                if let Some(expr) = expr {
                    return Err(RuntimeError::ReturnValue(expr.evaluate(environment)?));
                }
            }
            Statement::Expression(expr) => {
                expr.evaluate(environment)?;
            }
            Statement::VarDeclaration {
                variable,
                initializer,
            } => {
                let value = match initializer {
                    Some(expr) => Some(expr.evaluate(environment.clone())?),
                    None => None,
                };
                environment.borrow().define(variable.as_ref(), value);
            }
            Statement::Block(statements) => {
                let environment = Rc::new(RefCell::new(Environment::local(environment.clone())));

                for statement in statements {
                    statement.value.execute(environment.clone())?;
                }
            }
            Statement::If {
                condition,
                then_,
                else_,
            } => {
                let conditional = condition.evaluate(environment.clone())?;
                if conditional.is_truthy() {
                    then_.value.execute(environment)?;
                } else if let Some(else_) = else_ {
                    else_.value.execute(environment)?;
                }
            }
            Statement::While { condition, body } => {
                while condition.evaluate(environment.clone())?.is_truthy() {
                    body.value.execute(environment.clone())?;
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
                init.value.execute(environment.clone())?;
                while let Some(cond) = conditional
                    && cond.evaluate(environment.clone())?.is_truthy()
                {
                    statement.value.execute(environment.clone())?;
                    if let Some(increment) = increment {
                        increment.evaluate(environment.clone())?;
                    }
                }
            }
            Statement::FunDeclaration(function) => {
                let name = &function.as_ref().name;

                // First the current environment is captured, passed as closure to the function
                let closure = environment.clone();
                let function = Box::new(LoxFunction::new(
                    function.as_ref().clone(),
                    closure.clone(),
                    false,
                ));

                // then the function is stored in the environment itself, to be accessible.
                environment
                    .borrow()
                    .define(name.as_ref(), Some(Value::callable(function)));
            }
            Statement::ClassDeclaraion {
                name,
                superclass,
                methods,
            } => {
                let superclass = if let Some(superclass) = superclass {
                    let value = superclass.evaluate(environment.clone())?;
                    match value {
                        Value::Class(klass) => Some(klass),
                        _ => return Err(RuntimeError::SuperClassNotAClass(superclass.clone())),
                    }
                } else {
                    None
                };

                environment.borrow().define(name.as_ref(), None);

                let methods = methods
                    .iter()
                    .map(|method| {
                        let method_name = method.name.to_string();
                        let initializer = method_name.eq(LoxClass::INITIALIZER);
                        (
                            method_name,
                            LoxFunction::new(
                                method.value.clone(),
                                environment.clone(),
                                initializer,
                            ),
                        )
                    })
                    .collect::<HashMap<_, _>>();

                let klass = LoxClass::new(name.as_ref(), methods, superclass);
                environment
                    .borrow()
                    .assign(name.as_ref(), Value::Class(Box::new(klass)))
                    .map_err(|_| RuntimeError::UndefinedIdent(name.clone()))?;
            }
        }
        Ok(Value::Nil)
    }
}
