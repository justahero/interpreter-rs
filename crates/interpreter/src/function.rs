use std::{cell::RefCell, rc::Rc};

use ci_parser::{Spanned, Statement, Variable};

use crate::{Environment, Execute, LoxCallable, RuntimeError, Value};

/// A defined function in lox.
#[derive(Debug, Clone)]
pub struct LoxFunction {
    /// The name of the function
    pub name: Spanned<Variable>,
    /// The function parameters.
    pub parameters: Vec<Spanned<Variable>>,
    /// The block statement.
    pub body: Vec<Spanned<Statement>>,
    /// The fixed enclosing environment at time of declaration.
    pub closure: Rc<RefCell<Environment>>,
}

impl LoxFunction {
    pub fn new(
        name: Spanned<Variable>,
        parameters: Vec<Spanned<Variable>>,
        body: Vec<Spanned<Statement>>,
        closure: Rc<RefCell<Environment>>,
    ) -> Self {
        Self {
            name,
            parameters,
            body,
            closure,
        }
    }
}

impl LoxCallable for LoxFunction {
    fn arity(&self) -> usize {
        self.parameters.len()
    }

    fn call(&self, arguments: &[Value]) -> Result<Value, RuntimeError> {
        let environment = Rc::new(RefCell::new(Environment::local(self.closure.clone())));

        for (param, arg) in self.parameters.iter().zip(arguments.iter()) {
            environment
                .borrow()
                .define(param.as_ref(), Some(arg.clone()));
        }

        execute_block(&self.body, environment)
    }
}

impl std::fmt::Display for LoxFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<fn {}>", self.name.as_ref())
    }
}

fn execute_block(
    statements: &[Spanned<Statement>],
    environment: Rc<RefCell<Environment>>,
) -> Result<Value, RuntimeError> {
    for statement in statements.iter() {
        statement.execute(environment.clone())?;
    }

    Ok(Value::Nil)
}
