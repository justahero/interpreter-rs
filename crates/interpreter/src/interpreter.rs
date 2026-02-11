use ci_parser::LoxParser;

use crate::{Evaluate, RuntimeError, Value};

#[derive(Debug)]
pub struct Interpreter<'a> {
    pub parser: LoxParser<'a>,
}

impl<'a> Interpreter<'a> {
    pub fn new(parser: LoxParser<'a>) -> Self {
        Self { parser }
    }

    /// Main entry point to start evaluation.
    pub fn evaluate(&self) -> Result<Value, RuntimeError> {
        let result = self.parser.parse()?;
        result.evaluate()
    }
}

#[cfg(test)]
mod tests {}
