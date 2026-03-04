use std::sync::{Arc, Mutex};

use ci_parser::{Spanned, Statement, Variable};

use crate::{Environment, Execute, Interpreter, LoxCallable, RuntimeError, Value};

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
    pub closure: Environment,
}

impl LoxFunction {
    pub fn new(
        name: Spanned<Variable>,
        parameters: Vec<Spanned<Variable>>,
        body: Vec<Spanned<Statement>>,
        closure: Environment,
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

    fn call(
        &self,
        arguments: &[Value],
        interpreter: &mut Interpreter,
    ) -> Result<Value, RuntimeError> {
        // Add new environment with attached / linked read-only closure
        interpreter.push_environment(Arc::new(Mutex::new(Environment::new_local(Arc::new(
            Mutex::new(self.closure.clone()),
        )))));

        for (param, arg) in self.parameters.iter().zip(arguments.iter()) {
            interpreter.define(param.as_ref(), Some(arg.clone()))?;
        }

        let result = execute_block(&self.body, interpreter);
        interpreter.pop_environment();
        result
    }
}

impl std::fmt::Display for LoxFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<fn {}>", self.name.as_ref())
    }
}

fn execute_block(
    statements: &[Spanned<Statement>],
    interpreter: &mut Interpreter,
) -> Result<Value, RuntimeError> {
    for statement in statements.iter() {
        statement.execute(interpreter)?;
    }

    Ok(Value::Nil)
}
