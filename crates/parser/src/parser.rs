use chumsky::{Parser, error::Rich, extra, input::ValueInput, span::SimpleSpan};
use ci_scanner::{Scanner, Token};

use crate::{Expr, ParserError, binary::binary_expr, literal::primary, unary::unary_expr};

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

    /// Creates a [`LoxParser`] from input, avoiding to expose the [`Scanner`].
    pub fn scan(input: &'a str) -> Self {
        LoxParser::new(Scanner::new(input))
    }

    /// Expose source
    pub fn source(&self) -> &'a str {
        self.scanner.source()
    }

    /// Parse the incoming tokens
    pub fn parse(self) -> Result<Expr, Vec<ParserError>> {
        parser()
            .parse(self.scanner.scan_tokens())
            .into_result()
            .map_err(|errors| errors.iter().map(|error| error.into()).collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use crate::LoxParser;

    #[test]
    fn test_parser() {
        let _result = LoxParser::scan("var language = \"lox\"").parse();
        // TODO: implement parser to support above lox source.
    }
}
