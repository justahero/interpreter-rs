use std::{cell::RefCell, rc::Rc};

use ci_parser::{Function, Spanned, Statement};

use crate::{Environment, Execute, LoxCallable, RuntimeError, Value, class::LoxInstance};

/// A defined function in lox.
#[derive(Debug, Clone)]
pub struct LoxFunction {
    /// The associated function as method.
    pub method: Function,
    /// The fixed enclosing environment at time of declaration.
    pub closure: Rc<RefCell<Environment>>,
}

impl LoxFunction {
    pub fn new(method: Function, closure: Rc<RefCell<Environment>>) -> Self {
        Self { method, closure }
    }

    /// Bind the given [`LoxInstance`] to the new function.
    pub fn bind(&self, instance: &LoxInstance) -> Self {
        let environment = Rc::new(RefCell::new(Environment::local(self.closure.clone())));
        environment
            .borrow()
            .define("this", Some(Value::Instance(Box::new(instance.clone()))));

        Self::new(self.method.clone(), environment)
    }
}

impl LoxCallable for LoxFunction {
    fn arity(&self) -> usize {
        self.method.parameters.len()
    }

    fn call(&self, arguments: &[Value]) -> Result<Value, RuntimeError> {
        let environment = Rc::new(RefCell::new(Environment::local(self.closure.clone())));

        for (param, arg) in self.method.parameters.iter().zip(arguments.iter()) {
            environment
                .borrow()
                .define(param.as_ref(), Some(arg.clone()));
        }

        execute_block(&self.method.statements, environment)
    }
}

impl std::fmt::Display for LoxFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<fn {}>", self.method.name)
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
