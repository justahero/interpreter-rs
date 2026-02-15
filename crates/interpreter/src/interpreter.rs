use ci_parser::{Spanned, Statement};

use crate::{Environment, Execute, RuntimeError};

#[allow(dead_code)]
pub struct Interpreter {
    /// Global variables environment
    environment: Environment,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            environment: Environment::global(),
        }
    }

    /// Main entry point to start evaluation.
    pub fn interpret(
        &mut self,
        statements: Vec<Spanned<Statement>>,
    ) -> Result<(), Vec<RuntimeError>> {
        let mut errors = Vec::new();
        for statement in statements {
            match statement.value.execute(&mut self.environment) {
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
        assert!(interpret("var language = \"lox\"; print language;").is_ok());
    }
}
