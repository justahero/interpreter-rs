use chumsky::{Parser, error::Rich, extra, input::ValueInput, prelude::*, span::SimpleSpan};
use ci_scanner::Token;

use crate::{Expr, parser::expr_parser};

#[derive(Debug)]
pub enum Statement {
    /// A print statement, e.g. `print "Hello";`
    Print(Spanned<Expr>),
    /// An expression statement, e.g. `(1 * 2);`
    Expression(Spanned<Expr>),
}

impl Statement {
    pub fn print(expr: Spanned<Expr>) -> Self {
        Self::Print(expr)
    }
}

/// Parses an expression statement, e.g. `1 + 2;`
pub fn expr_statement_parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Statement, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    expr_parser()
        .then(just(Token::Semicolon))
        .map(|(expr, _semicolon)| Statement::Expression(expr))
        .labelled("expression")
}

/// Parses statement, e.g. `print (1 * 2);`
pub fn print_parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Statement, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    just(Token::PrintKw)
        .then(expr_parser())
        .then(just(Token::Semicolon))
        .map(|((_print, expr), _semicolon)| Statement::print(expr))
        .labelled("print")
}

/// Parses a statement.
pub fn statement<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Statement, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    print_parser().or(expr_statement_parser())
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{StmtResult, statement::statement, tests::scan_tokens};

    /// Helper function to parse a statement
    fn parse_stmt(input: &str) -> StmtResult<'_> {
        statement().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parse_print_statement() {
        assert!(parse_stmt("print \"hello world\";").is_ok());
    }

    #[test]
    fn parse_invalid_print_statement() {
        assert!(parse_stmt("print \"hello world\";;").is_err());
    }

    #[test]
    fn parse_expression_statement() {
        assert!(parse_stmt("(1 * 3 + (8 / 2) + 1);").is_ok());
    }
}
