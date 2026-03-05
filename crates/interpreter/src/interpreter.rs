use std::sync::{Arc, Mutex};

use ci_parser::{Spanned, Statement};

use crate::{Environment, Execute, RuntimeError, Value};

/// The interpreter that runs the syntax tree and manages environments.
#[derive(Debug)]
pub struct Interpreter {
    /// Global variables environment
    globals: Arc<Mutex<Environment>>,
    /// The stack of local environments,
    environments: Vec<Arc<Mutex<Environment>>>,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            globals: Arc::new(Mutex::new(Environment::new())),
            environments: Vec::new(),
        }
    }

    /// Main entry point to start evaluation.
    pub fn interpret(
        &mut self,
        statements: Vec<Spanned<Statement>>,
    ) -> Result<(), Vec<RuntimeError>> {
        let mut errors = Vec::new();
        for statement in statements {
            match statement.value.execute(self) {
                Ok(_) => (),
                Err(error) => errors.push(error),
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(())
    }

    /// Defines a variable in the environment stack.
    pub fn define(&mut self, name: &str, value: Option<Value>) -> Result<(), RuntimeError> {
        self.environment().lock()?.define(name, value);
        Ok(())
    }

    /// Assign a value to the variable by name, delegates to current environment.
    pub fn assign(&mut self, name: &str, value: Value) -> Result<(), RuntimeError> {
        self.environment().lock()?.assign(name, value)?;
        Ok(())
    }

    /// Returns the current environment.
    pub fn environment(&self) -> Arc<Mutex<Environment>> {
        if let Some(enclosing) = self.environments.last() {
            return enclosing.clone();
        }
        self.globals.clone()
    }

    /// Add a new local environment
    ///
    /// TODO: check if the enclosing one should be the parent of the last current local environment.
    pub fn push_environment(&mut self, enclosing: Arc<Mutex<Environment>>) {
        self.environments.push(enclosing);
    }

    /// Removes the current local environment
    pub fn pop_environment(&mut self) {
        self.environments.pop();
    }
}

#[cfg(test)]
mod tests {
    use ci_parser::LoxParser;

    use crate::{Interpreter, RuntimeError};

    /// Helper function to parse source, then interpret it
    fn interpret(source: &str) -> Result<(), Vec<RuntimeError>> {
        let parser = LoxParser::scan(source);
        let statements = parser.parse_program().expect("Failed to parse program");
        Interpreter::new().interpret(statements)
    }

    #[test]
    fn interpret_print_variable() {
        let source = r#"
            var language = "lox";
            print language;
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_nested_environments() {
        let source = r#"
            var a = "global a";
            var b = "global b";
            var c = "global c";
            {
                var a = "outer a";
                var b = "outer b";
                {
                    var a = "inner a";
                    print a;
                    print b;
                    print c;
                }
                print a;
                print b;
                print c;
            }
            print a;
            print b;
            print c;
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_custom_function() {
        let source = r#"
            fun print_hello() {
                print "hello";
            }
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_function_that_uses_parameter() {
        let source = r#"
            fun count(n) {
                print n;
            }
            count(1);
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_function_with_return() {
        let source = r#"
            fun count(n) {
                while (n < 100) {
                    if (n == 3) return n;
                    n = n + 1;
                }
            }
            count(0 + 1);
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_nested_closure() {
        let source = r#"
            fun makeCounter() {
                var i = 0;
                fun count() {
                    i = i + 1;
                    print i;
                }

                return count;
            }

            var counter = makeCounter();
            counter(); // "1".
            counter(); // "2".
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_recursive_function_fibonacci() {
        let source = r#"
            fun fib(n) {
                if (n <= 1) return n;
                return fib(n - 2) + fib(n - 1);
            }
            for (var i = 0; i < 20; i = i + 1) {
                print fib(i);
            }
        "#;
        assert!(interpret(source).is_ok());
    }
}
