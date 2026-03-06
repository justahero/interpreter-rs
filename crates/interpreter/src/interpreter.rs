use std::{cell::RefCell, collections::HashMap, rc::Rc};

use ci_parser::{Expr, Spanned, Statement};

use crate::{Clock, Environment, Execute, RuntimeError, Value};

#[derive(Debug)]
pub(crate) struct LocalInfo {
    pub distance: usize,
    pub _slot: usize,
}

impl LocalInfo {
    pub fn new(distance: usize, slot: usize) -> Self {
        Self {
            distance,
            _slot: slot,
        }
    }
}

/// The interpreter that runs the syntax tree and manages environments.
#[derive(Debug)]
pub struct Interpreter {
    /// The stack of local environments,
    environment: Rc<RefCell<Environment>>,
    /// The global environment
    globals: Rc<RefCell<Environment>>,
    /// A map of all resolved local variables, by expression id to distance & slots
    /// TODO: change usize to a NewType, e.g. ExprId
    locals: HashMap<usize, LocalInfo>,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    pub fn new() -> Self {
        let globals = Environment::new();
        globals.define("clock", Some(Value::Callable(Box::new(Clock::new()))));
        let globals = Rc::new(RefCell::new(globals));

        Self {
            globals: globals.clone(),
            environment: globals.clone(),
            locals: HashMap::new(),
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

    /// Resolves a variable with distance to found scope.
    pub fn resolve(&mut self, expr: &Spanned<Expr>, distance: usize, slot: usize) {
        self.locals
            .insert(expr.id(), LocalInfo::new(distance, slot));
    }

    /// Looks up a previously declared & defined variable, then accesses it
    pub fn lookup_variable(&self, name: &str, expr: &Spanned<Expr>) -> Result<Value, RuntimeError> {
        match self.locals.get(&expr.id()) {
            Some(info) => {
                // local variable
                Ok(self.environment.borrow().get_at(info.distance, name)?)
            }
            None => {
                // global variable
                Ok(self.globals.borrow().get(name)?)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ci_parser::LoxParser;

    use crate::{Interpreter, Resolver, RuntimeError};

    /// Helper function to parse source, then interpret it
    fn interpret(source: &str) -> Result<(), Vec<RuntimeError>> {
        let parser = LoxParser::scan(source);
        let statements = parser.parse_program().expect("Failed to parse program");
        let mut interpreter = Interpreter::new();

        let result = Resolver::new(&mut interpreter).resolve(&statements);
        result.expect("Failed to resolve values");

        interpreter.interpret(statements)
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
    fn interpret_ambiguous_nested_closure() {
        let source = r#"
        var a = "global";
        {
            fun showA() {
                print a;
            }
            showA();
            var a = "block";
            showA();
        }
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
            print fib(3);
        "#;
        assert!(interpret(source).is_ok());
    }
}
