use chumsky::{Parser, error::Rich, extra, input::ValueInput, prelude::*, span::SimpleSpan};
use ci_scanner::Token;

use crate::{Expr, Variable, block::block_parser, parser::expr_parser};

#[derive(Debug)]
pub enum Statement {
    /// A print statement, e.g. `print "Hello";`
    Print(Spanned<Expr>),
    /// An expression statement, e.g. `(1 * 2);`
    Expression(Spanned<Expr>),
    /// A variable declaration.
    VarDeclaration(Spanned<Variable>, Option<Spanned<Expr>>),
    /// Block statement.
    Block(Vec<Spanned<Statement>>),
}

impl Statement {
    pub fn print(expr: Spanned<Expr>) -> Self {
        Self::Print(expr)
    }
}

/// Parses an expression statement, e.g. `1 + 2;`
///
/// Grammar rule: `exprStmt → expression ";" ;`
pub fn expr_statement<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    expr_parser()
        .then_ignore(just(Token::Semicolon))
        .map_with(|expr, e| Statement::Expression(expr).with_span(e.span()))
        .labelled("expression")
}

/// Parses statement, e.g. `print (1 * 2);`
///
/// Grammar rule: `printStmt → "print" expression ";" ;`
pub fn print_statement<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    just(Token::PrintKw)
        .ignore_then(expr_parser())
        .then_ignore(just(Token::Semicolon))
        .map_with(|expr, e| Statement::print(expr).with_span(e.span()))
        .labelled("print")
}

/// Parses a statement.
///
/// Grammar rule:
/// `statement → exprStmt | printStmt | block ;`
pub fn statement<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    expr_statement().or(print_statement().or(block_parser()))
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
