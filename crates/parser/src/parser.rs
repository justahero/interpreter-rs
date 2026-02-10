use chumsky::{Parser, error::Rich, extra, input::ValueInput, span::SimpleSpan};
use interpreter_scanner::{Scanner, Token};

use crate::{Expr, binary::binary_expr, literal::primary, unary::unary_expr};

/// Implements the parser combinator.
pub fn parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Expr, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    binary_expr().or(unary_expr()).or(primary())
}

#[derive(Debug)]
pub struct LoxParser<'a> {
    scanner: Scanner<'a>,
}

impl<'a> LoxParser<'a> {
    pub fn new(scanner: Scanner<'a>) -> Self {
        Self { scanner }
    }

    /// Expose source
    pub fn source(&self) -> &'a str {
        self.scanner.source()
    }

    /// Parse the incoming tokens
    pub fn parse(self) -> Result<Expr, Vec<Rich<'a, Token>>> {
        parser().parse(self.scanner.scan_tokens()).into_result()
    }
}

#[cfg(test)]
mod tests {
    use crate::LoxParser;
    use interpreter_scanner::Scanner;

    #[test]
    fn test_parser() {
        let scanner: Scanner<'_> = Scanner::new("var language = \"lox\"");
        let _result = LoxParser::new(scanner).parse();
        // TODO: implement parser to support above lox source.
        // assert!(result.is_ok());
    }
}
