use chumsky::{Parser, error::Rich, extra, input::ValueInput, prelude::*, span::SimpleSpan};
use ci_scanner::{Scanner, Token};

use crate::{
    Expr, ParserError,
    binary::binary_expr,
    literal::primary,
    statement::{Statement, statement},
    unary::unary_expr,
};

/// Implements the parser combinator.
pub fn expr_parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    binary_expr().or(unary_expr()).or(primary())
}

/// Implements the program parser, parses statements
pub fn program_parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Vec<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    statement().repeated().collect::<Vec<_>>()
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

    /// Parses an expression from tokens
    pub fn parse(self) -> Result<Spanned<Expr>, Vec<ParserError>> {
        expr_parser()
            .parse(self.scanner.scan_tokens())
            .into_result()
            .map_err(|errors| errors.iter().map(|error| error.into()).collect::<Vec<_>>())
    }

    /// Parse a full program / statements.
    pub fn parse_program(self) -> Result<Vec<Statement>, Vec<ParserError>> {
        program_parser()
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
