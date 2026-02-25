use std::{cell::RefCell, rc::Rc};

use ci_parser::{Spanned, Statement};

use crate::{Environment, Execute, RuntimeError};

#[allow(dead_code)]
pub struct Interpreter {
    /// Global variables environment
    environment: Rc<RefCell<Environment>>,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            environment: Rc::new(RefCell::new(Environment::global())),
        }
    }

    /// Main entry point to start evaluation.
    pub fn interpret(
        &mut self,
        statements: Vec<Spanned<Statement>>,
    ) -> Result<(), Vec<RuntimeError>> {
        let mut errors = Vec::new();
        for statement in statements {
            match statement.value.execute(self.environment.clone()) {
                Ok(_) => (),
                Err(error) => errors.push(error),
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }

        Ok(())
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
}
