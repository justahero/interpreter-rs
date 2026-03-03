#![allow(unused_imports)]
use chumsky::{
    Parser,
    error::Rich,
    extra,
    input::ValueInput,
    prelude::*,
    span::{SimpleSpan, Spanned as ChumskySpanned},
};
use ci_scanner::Token;

use crate::literal::ident;
use crate::parser::program_parser;
use crate::{Expr, Variable, declaration::var_declaration, parser::expression};

#[derive(Debug, Clone)]
pub struct ForLoopStmt {
    /// Variable initializer
    pub init: ChumskySpanned<Statement>,
    /// Conditional expression
    pub conditional: Option<ChumskySpanned<Expr>>,
    /// Update expression, e.g. increment
    pub increment: Option<ChumskySpanned<Expr>>,
    /// The statement to execute
    pub statement: ChumskySpanned<Statement>,
}

impl ForLoopStmt {
    pub fn new(
        init: ChumskySpanned<Statement>,
        conditional: Option<ChumskySpanned<Expr>>,
        update: Option<ChumskySpanned<Expr>>,
        statement: ChumskySpanned<Statement>,
    ) -> Self {
        Self {
            init,
            conditional,
            increment: update,
            statement,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Statement {
    /// Debug or Dummy statement
    Dummy,
    /// A print statement, e.g. `print "Hello";`
    Print(crate::Spanned<Expr>),
    /// A return statement, e.g. `return 1;`
    Return(Option<crate::Spanned<Expr>>),
    /// An expression statement, e.g. `(1 * 2);`
    Expression(ChumskySpanned<Expr>),
    /// A variable declaration.
    VarDeclaration(ChumskySpanned<Variable>, Option<ChumskySpanned<Expr>>),
    /// Block statement.
    Block(Vec<ChumskySpanned<Self>>),
    /// If-Then-Else-block statement
    If(
        ChumskySpanned<Expr>,
        Box<ChumskySpanned<Self>>,
        Option<Box<ChumskySpanned<Self>>>,
    ),
    /// While loop statement
    While(ChumskySpanned<Expr>, Box<ChumskySpanned<Self>>),
    /// For loop statement
    For(Box<ForLoopStmt>),
    /// A function declaration
    FunDeclaration(
        ChumskySpanned<Variable>,
        Vec<ChumskySpanned<Variable>>,
        Box<ChumskySpanned<Statement>>,
    ),
}

impl Statement {
    pub fn print(expr: ChumskySpanned<Expr>) -> Self {
        Self::Print(expr.into())
    }

    pub fn r#return(expr: Option<ChumskySpanned<Expr>>) -> Self {
        Self::Return(expr.map(From::from))
    }

    pub fn expression(expr: ChumskySpanned<Expr>) -> Self {
        Self::Expression(expr.into())
    }

    pub fn while_loop(expr: ChumskySpanned<Expr>, statement: ChumskySpanned<Statement>) -> Self {
        Self::While(expr, Box::new(statement))
    }

    pub fn for_loop(
        init: ChumskySpanned<Self>,
        conditional: Option<ChumskySpanned<Expr>>,
        update: Option<ChumskySpanned<Expr>>,
        statement: ChumskySpanned<Self>,
    ) -> Self {
        Self::For(Box::new(ForLoopStmt::new(
            init,
            conditional,
            update,
            statement,
        )))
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
        .map(Statement::expression)
        .spanned()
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
        .map(Statement::print)
        .spanned()
        .labelled("print")
}

/// Parses a return statement, e.g. `return "test";`
///
/// Grammar rule: `returnStmt → "return" expression? ";" ;`
pub fn return_stmt<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    just(Token::ReturnKw)
        .ignore_then(expression().or_not())
        .then_ignore(just(Token::Semicolon))
        .map(Statement::r#return)
        .spanned()
        .labelled("return")
}

/// Parses a statement.
///
/// Grammar rule:
/// `statement → varDecl | exprStmt | forStmt | ifStmt | printStmt | block ;`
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
    let parentheses = expression()
        .clone()
        .delimited_by(just(Token::LeftParen), just(Token::RightParen))
        .labelled("parentheses");

    recursive(|expr| {
        let mut stmt = Recursive::declare();
        let mut for_stmt = Recursive::declare();
        let mut if_stmt = Recursive::declare();
        let mut while_stmt = Recursive::declare();
        let mut fun_decl = Recursive::declare();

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
                .or(for_stmt.clone())
                .or(if_stmt.clone())
                .or(print_stmt())
                .or(return_stmt())
                .or(while_stmt.clone())
                .or(block.clone());

            // for loop statement
            for_stmt.define({
                just(Token::ForKw)
                    .ignore_then(just(Token::LeftParen))
                    .ignore_then(var_declaration().or(expression_stmt()))
                    .then(expression().or_not())
                    .then_ignore(just(Token::Semicolon))
                    .then(expression().or_not())
                    .then_ignore(just(Token::RightParen))
                    .then(statement.clone())
                    .map_with(|(((init, cond), update), statement), e| {
                        Statement::for_loop(init, cond, update, statement).with_span(e.span())
                    })
                    .labelled("for")
            });

            // if-else statement
            if_stmt.define({
                just(Token::IfKw)
                    .ignore_then(parentheses.clone())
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
                    .ignore_then(parentheses.clone())
                    .then(statement.clone())
                    .map_with(|(expr, stmt), e| {
                        Statement::while_loop(expr, stmt).with_span(e.span())
                    })
                    .labelled("while")
            });

            fun_decl.define({
                let parameters = ident()
                    .separated_by(just(Token::Comma))
                    .collect::<Vec<_>>()
                    .labelled("parameters");

                just(Token::FunKw)
                    .ignore_then(ident())
                    .then(parameters.delimited_by(just(Token::LeftParen), just(Token::RightParen)))
                    .then(block.clone())
                    .map_with(|((ident, statements), block), e| {
                        Statement::FunDeclaration(ident, statements, Box::new(block))
                            .with_span(e.span())
                    })
            });

            // declaration rule
            statement.or(var_declaration()).or(fun_decl)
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
        statement().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parses_expression_statements() {
        assert!(parse_stmt("x = true;").is_ok());
        assert!(parse_stmt("x = x + 1;").is_ok());
    }

    #[test]
    fn parses_print_statement() {
        assert!(parse_stmt("print \"hello world\";").is_ok());
        assert!(parse_stmt("print 1;").is_ok());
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

    #[test]
    fn parses_for_loops() {
        assert!(parse_stmt(r#"for (var i = 0; i < 10; i = i + 1) print i;"#).is_ok());
        assert!(parse_stmt(r#"for (i = 0; i < 10; i = i + 1) { print i; }"#).is_ok());
        assert!(parse_stmt(r#"for (i = 0 ;; ) { print "hello"; }"#).is_ok());
    }
    #[test]
    fn parses_function_declaration() {
        assert!(parse_stmt("fun hello() { print 1; }").is_ok());
        assert!(parse_stmt("fun test(a, b) { a + b; }").is_ok());
    }

    #[test]
    fn parses_invalid_fun_declarations() {
        assert!(parse_stmt("fun test(a, b) print a;").is_err());
        assert!(parse_stmt("fun test { print a; }").is_err());
    }

    #[test]
    fn parses_return_statements() {
        assert!(parse_stmt("return;").is_ok());
        assert!(parse_stmt("return true;").is_ok());
        assert!(parse_stmt("return (1 + 2);").is_ok());
    }
}
