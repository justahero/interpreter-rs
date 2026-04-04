use std::{cell::RefCell, rc::Rc};

use ci_parser::{Spanned, Statement};

use crate::{Clock, Environment, Execute, RuntimeError, Value};

/// The interpreter that runs the syntax tree and manages environments.
#[derive(Debug)]
pub struct Interpreter {
    /// The stack of local environments,
    environment: Rc<RefCell<Environment>>,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    pub fn new() -> Self {
        let environment = Environment::new();
        environment.define("clock", Some(Value::Callable(Box::new(Clock::new()))));
        let environment = Rc::new(RefCell::new(environment));

        Self { environment }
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

    #[test]
    fn interpret_minimal_class_declaration() {
        let source = r#"
            class Bagel {}
            var bagel = Bagel();
            print bagel;
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_class_instance() {
        let source = r#"
            class Bacon {}
            Bacon();
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_class_with_single_method() {
        let source = r#"
            class Bacon {
                eat() {
                    print "Crunch crunch crunch!";
                }
            }
            Bacon().eat(); // Prints "Crunch crunch crunch!".
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_class_referencing_this_in_method() {
        let source = r#"
            class Speaker {
                speak() {
                    print this;
                }
            }

            var hello = Speaker().speak;
            hello();
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_class_with_added_field_after_creation() {
        let source = r#"
            class Cake {}
            var cake = Cake();
            cake.rating = 5;
            print cake.rating;
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_complex_class_using_this_keyword() {
        let source = r#"
            class Cake {
                taste() {
                    var adjective = "delicious";
                    print "The " + this.flavor + " cake is " + adjective + "!";
                }
            }

            var cake = Cake();
            cake.flavor = "German chocolate";
            cake.taste(); // Prints "The German chocolate cake is delicious!".
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_class_that_generates_callback_function() {
        let source = r#"
            class Thing {
                getCallback() {
                    fun localFunction() {
                        print this;
                    }
                        
                    return localFunction;
                }
            }

            var callback = Thing().getCallback();
            callback();
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_class_constructor_again() {
        let source = r#"
            class Foo {
                init() {
                    print this;
                }
            }
            var foo = Foo();
            print foo.init();
        "#;
        assert!(interpret(source).is_ok());
    }

    #[test]
    fn interpret_superclass_is_not_defined_returns_error() {
        let source = r#"
            class Foo < Bar {}
        "#;
        assert!(interpret(source).is_err());
    }

    #[test]
    fn interpret_superclass_is_not_a_class_returns_error() {
        let source = r#"
            var NotAClass = "I am totally not a class";
            class Subclass < NotAClass {} // ?!
        "#;
        assert!(interpret(source).is_err());
    }

    #[test]
    fn interpret_class_with_existing_superclass() {
        let source = r#"
            class Bar {
                speak(n) {
                    print n;
                }
            }

            class Foo < Bar {}
        "#;
        assert!(interpret(source).is_ok());
    }
}
