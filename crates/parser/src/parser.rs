use chumsky::{Parser, error::Rich, extra, input::ValueInput, prelude::*, span::SimpleSpan};
use ci_scanner::{Scanner, Token};

use crate::{
    Expr, ParserError,
    assignment::assignment_expr,
    binary::binary_expr,
    declaration::var_declaration,
    literal::primary,
    statement::{Statement, statement},
};

/// Implements the top level expression parser.
///
/// Top level Lox grammar rule:
/// assignment → IDENTIFIER "=" assignment
///            | equality ;
///
pub fn expr_parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    let equality = binary_expr().or(primary());
    assignment_expr().or(equality)
}

/// Declaration grammar rule:
///
/// `declaration → varDecl | statement ;`
pub fn declaration<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    var_declaration().or(statement())
}

/// Implements the program parser, parses statements
pub fn program_parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Vec<Spanned<Statement>>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    declaration().repeated().collect::<Vec<_>>()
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
    pub fn parse(self) -> Result<crate::Spanned<Expr>, Vec<ParserError>> {
        expr_parser()
            .parse(self.scanner.scan_tokens())
            .into_result()
            .map(|expression| expression.into())
            .map_err(|errors| errors.iter().map(|error| error.into()).collect::<Vec<_>>())
    }

    /// Parse a full program / statements.
    pub fn parse_program(self) -> Result<Vec<crate::Spanned<Statement>>, Vec<ParserError>> {
        program_parser()
            .parse(self.scanner.scan_tokens())
            .into_result()
            .map(|statements| statements.into_iter().map(Into::into).collect::<Vec<_>>())
            .map_err(|errors| errors.iter().map(|error| error.into()).collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use crate::{LoxParser, ParserError, Spanned, Statement};

    /// Helper function to parse source input.
    ///
    /// Statements need to end with semicolon.
    fn parse(input: &str) -> Result<Vec<Spanned<Statement>>, Vec<ParserError>> {
        LoxParser::scan(input).parse_program()
    }

    #[test]
    fn test_parser() {
        assert!(parse("var language = \"lox\";").is_ok())
    }
}
