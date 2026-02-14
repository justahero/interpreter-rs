use ci_parser::{Spanned, Statement};

use crate::{Environment, Execute, RuntimeError};

#[allow(dead_code)]
pub struct Interpreter {
    /// Global variables environment
    environment: Environment,
    /// All statements to interpret.
    statements: Vec<Spanned<Statement>>,
}

impl Interpreter {
    pub fn new(statements: Vec<Spanned<Statement>>) -> Self {
        Self {
            environment: Environment::new(),
            statements,
        }
    }

    /// Main entry point to start evaluation.
    pub fn interpret(self) -> Result<(), Vec<RuntimeError>> {
        let Self {
            mut environment,
            statements,
        } = self;

        let mut errors = Vec::new();
        for statement in statements {
            match statement.value.execute(&mut environment) {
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
        Interpreter::new(statements).interpret()
    }

    #[test]
    fn interpret_print_variable() {
        assert!(interpret("var language = \"lox\"; print language;").is_ok());
    }
}
