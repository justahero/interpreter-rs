#![allow(unused_imports)]
use chumsky::{Parser, error::Rich, extra, input::ValueInput, prelude::*, span::SimpleSpan};
use ci_scanner::Token;

use crate::parser::program_parser;
use crate::{Expr, Variable, declaration::var_declaration, parser::expression};

#[derive(Debug)]
pub enum Statement {
    /// Debug or Dummy statement
    Dummy,
    /// A print statement, e.g. `print "Hello";`
    Print(Spanned<Expr>),
    /// An expression statement, e.g. `(1 * 2);`
    Expression(Spanned<Expr>),
    /// A variable declaration.
    VarDeclaration(Spanned<Variable>, Option<Spanned<Expr>>),
    /// Block statement.
    Block(Vec<Spanned<Statement>>),
    /// If-Then-Else-block statement
    If(
        Spanned<Expr>,
        Box<Spanned<Statement>>,
        Option<Box<Spanned<Statement>>>,
    ),
    /// While loop statement
    While(Spanned<Expr>, Box<Spanned<Statement>>),
}

impl Statement {
    pub fn print(expr: Spanned<Expr>) -> Self {
        Self::Print(expr)
    }

    pub fn while_loop(expr: Spanned<Expr>, statement: Spanned<Statement>) -> Self {
        Self::While(expr, Box::new(statement))
    }
}

/// Parses an expression statement, e.g. `1 + 2;`
///
/// Grammar rule: `exprStmt → expression ";" ;`
pub fn expression_stmt<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    expression()
        .then_ignore(just(Token::Semicolon))
        .map_with(|expr, e| Statement::Expression(expr).with_span(e.span()))
        .labelled("expression")
}

/// Parses statement, e.g. `print (1 * 2);`
///
/// Grammar rule: `printStmt → "print" expression ";" ;`
pub fn print_stmt<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    just(Token::PrintKw)
        .ignore_then(expression())
        .then_ignore(just(Token::Semicolon))
        .map_with(|expr, e| Statement::print(expr).with_span(e.span()))
        .labelled("print")
}

/// Parses a statement.
///
/// Grammar rule:
/// `statement → varDecl | exprStmt | ifStmt | printStmt | block ;`
///
/// Good information on infinite left recursion can be found
/// * https://github.com/zesterer/chumsky/issues/605
/// * https://github.com/zesterer/chumsky/issues/922
/// * https://github.com/zesterer/chumsky/discussions/575
pub fn statement<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    let conditional = expression()
        .clone()
        .delimited_by(just(Token::LeftParen), just(Token::RightParen))
        .labelled("conditional");

    recursive(|expr| {
        let mut stmt = Recursive::declare();
        let mut if_stmt = Recursive::declare();
        let mut while_stmt = Recursive::declare();

        // TODO: re-evaluate, the declarations and `statement` rule seem a little off, clean up.
        stmt.define({
            let block = expr
                .clone()
                .repeated()
                .collect::<Vec<_>>()
                .delimited_by(just(Token::LeftBrace), just(Token::RightBrace))
                .map_with(|statements, e| Statement::Block(statements).with_span(e.span()))
                .labelled("block");

            // statement rule
            let statement = expression_stmt()
                .or(if_stmt.clone())
                .or(print_stmt())
                .or(while_stmt.clone())
                .or(block);

            // if-else statement
            if_stmt.define({
                just(Token::IfKw)
                    .ignore_then(conditional.clone())
                    .then(statement.clone())
                    .then(
                        just(Token::ElseKw)
                            .ignore_then(statement.clone())
                            .or_not()
                            .map(|stmt| stmt.map(Box::new)),
                    )
                    .map_with(|((expr, then_stmt), else_stmt), e| {
                        Statement::If(expr, Box::new(then_stmt), else_stmt).with_span(e.span())
                    })
                    .labelled("if")
            });

            // while block statement
            while_stmt.define({
                just(Token::WhileKw)
                    .ignore_then(conditional.clone())
                    .then(statement.clone())
                    .map_with(|(expr, stmt), e| {
                        Statement::while_loop(expr, stmt).with_span(e.span())
                    })
                    .labelled("while")
            });

            // declaration rule
            var_declaration().or(statement)
        });

        stmt
    })
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{StmtResult, statement::statement, tests::scan_tokens};

    /// Helper function to parse a statement
    fn parse_stmt(input: &str) -> StmtResult<'_> {
        let result = statement().parse(scan_tokens(input)).into_result();
        dbg!(&result);
        result
    }

    #[test]
    fn parses_expression_statements() {
        assert!(parse_stmt("x = true;").is_ok());
        assert!(parse_stmt("x = x + 1;").is_ok());
    }

    #[test]
    fn parses_print_statement() {
        assert!(parse_stmt("print \"hello world\";").is_ok());
    }

    #[test]
    fn parses_invalid_print_statement() {
        assert!(parse_stmt("print \"hello world\";;").is_err());
    }

    #[test]
    fn parses_expression_statement() {
        assert!(parse_stmt("(1 * 3 + (8 / 2) + 1);").is_ok());
    }

    #[test]
    fn parses_blocks() {
        assert!(parse_stmt("{ {} }").is_ok());
        assert!(parse_stmt("{ var language = true; ").is_err());
        assert!(parse_stmt("{ print 1; }").is_ok());
    }

    #[test]
    fn parses_if() {
        let source = "if (1 == 2) print 42;";
        assert!(parse_stmt(source).is_ok());
    }

    #[test]
    fn parses_if_else() {
        let source = "if (1 == 2) { print 42; } else print 10;";
        assert!(parse_stmt(source).is_ok());
    }

    #[test]
    fn parses_if_else_with_blocks() {
        let source = "if (3 > 2) { print x; } else { print y; }";
        assert!(parse_stmt(source).is_ok());
    }

    #[test]
    fn parses_logical_blocks() {
        assert!(parse_stmt(r#"print "hi" or 2;"#).is_ok());
        assert!(parse_stmt(r#"print nil or "yes";"#).is_ok());
    }

    #[test]
    fn parses_while_statements() {
        assert!(parse_stmt(r#"while (false) print true;"#).is_ok());
        assert!(
            parse_stmt(
                r#"
                while (x < 5) {
                    print x;
                    x = x + 1;
                }"#
            )
            .is_ok()
        );
    }
}
