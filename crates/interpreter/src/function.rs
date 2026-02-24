use std::{cell::RefCell, rc::Rc};

use ci_parser::{Spanned, Statement, Variable};

use crate::{Environment, Execute, LoxCallable, RuntimeError, Value};

/// A defined function in lox.
#[derive(Debug, Clone)]
pub struct LoxFunction {
    /// The name of the function
    pub name: Spanned<String>,
    /// The function parameters.
    pub parameters: Vec<Spanned<Variable>>,
    /// The block statement.
    pub block: Spanned<Statement>,
}

impl LoxFunction {
    pub fn new(
        name: Spanned<String>,
        parameters: Vec<Spanned<Variable>>,
        block: Spanned<Statement>,
    ) -> Self {
        Self {
            name,
            parameters,
            block,
        }
    }
}

impl LoxCallable for LoxFunction {
    fn arity(&self) -> usize {
        self.parameters.len()
    }

    fn call(
        &self,
        arguments: &[Value],
        environment: Rc<RefCell<Environment>>,
    ) -> Result<Value, RuntimeError> {
        let environment = Environment::local(environment);

        for (param, arg) in self.parameters.iter().zip(arguments.iter()) {
            environment.define(param.value.to_string(), Some(arg.clone()));
        }

        self.block.execute(Rc::new(RefCell::new(environment)))?;
        Ok(Value::Nil)
    }
}

impl std::fmt::Display for LoxFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<fn {}>", self.name.value)
    }
}
