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

use crate::{
    Expr, Spanned, Variable, declaration::var_declaration, literal::ident, parser::expression,
};

#[derive(Debug, Clone)]
pub struct ForLoopStmt {
    /// Variable initializer
    pub init: Spanned<Statement>,
    /// Conditional expression
    pub condition: Option<Spanned<Expr>>,
    /// Update expression, e.g. increment
    pub increment: Option<Spanned<Expr>>,
    /// The statement to execute
    pub statement: Spanned<Statement>,
}

impl ForLoopStmt {
    pub fn new(
        init: Spanned<Statement>,
        condition: Option<Spanned<Expr>>,
        increment: Option<Spanned<Expr>>,
        statement: Spanned<Statement>,
    ) -> Self {
        Self {
            init,
            condition,
            increment,
            statement,
        }
    }
}

/// Represents a function type with name, arguments and body statements.
#[derive(Debug, Clone)]
pub struct Function {
    /// Name of the function
    pub name: Spanned<Variable>,
    /// The list of parameters
    pub parameters: Vec<Spanned<Variable>>,
    /// The list of statements inside the body
    pub statements: Vec<Spanned<Statement>>,
}

impl Function {
    pub fn new(
        name: Spanned<Variable>,
        parameters: Vec<Spanned<Variable>>,
        statements: Vec<Spanned<Statement>>,
    ) -> Self {
        Self {
            name,
            parameters,
            statements,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClassDeclaration {
    /// The name of the class.
    pub name: Spanned<Variable>,
    /// The superclass if present
    pub superclass: Option<Spanned<Expr>>,
    /// The list of methods.
    pub methods: Vec<Spanned<Function>>,
}

impl ClassDeclaration {
    pub fn new(
        name: Spanned<Variable>,
        superclass: Option<Spanned<Expr>>,
        methods: Vec<Spanned<Function>>,
    ) -> Self {
        Self {
            name,
            superclass,
            methods,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Statement {
    /// Debug or Dummy statement
    Dummy,
    /// A print statement, e.g. `print "Hello";`
    Print(Spanned<Expr>),
    /// A return statement, e.g. `return 1;`
    Return(Option<Spanned<Expr>>),
    /// An expression statement, e.g. `(1 * 2);`
    Expression(Spanned<Expr>),
    /// A variable declaration.
    VarDeclaration {
        variable: Spanned<Variable>,
        initializer: Option<Spanned<Expr>>,
    },
    /// Block statement.
    Block(Vec<Spanned<Self>>),
    /// If-Then-Else-block statement
    If {
        condition: Spanned<Expr>,
        then_: Box<Spanned<Self>>,
        else_: Option<Box<Spanned<Self>>>,
    },
    /// While loop statement
    While {
        condition: Spanned<Expr>,
        body: Box<Spanned<Self>>,
    },
    /// For loop statement
    For(Box<ForLoopStmt>),
    /// A function declaration
    FunDeclaration(Box<Function>),
    /// A class declaration
    ClassDeclaraion(Box<ClassDeclaration>),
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

    pub fn var_decl(
        variable: ChumskySpanned<Variable>,
        initializer: Option<ChumskySpanned<Expr>>,
    ) -> Self {
        Self::VarDeclaration {
            variable: variable.into(),
            initializer: initializer.map(|init| init.into()),
        }
    }

    pub fn fun_decl(
        ident: ChumskySpanned<Variable>,
        parameters: Vec<ChumskySpanned<Variable>>,
        body: Vec<ChumskySpanned<Statement>>,
    ) -> Self {
        let parameters = parameters.into_iter().map(From::from).collect::<Vec<_>>();
        let body = body.into_iter().map(From::from).collect::<Vec<_>>();
        Self::FunDeclaration(Box::new(Function::new(ident.into(), parameters, body)))
    }

    pub fn class_decl(
        name: ChumskySpanned<Variable>,
        superclass: Option<ChumskySpanned<Variable>>,
        methods: Vec<ChumskySpanned<Function>>,
    ) -> Self {
        let methods = methods.into_iter().map(From::from).collect::<Vec<_>>();
        let declaration = ClassDeclaration::new(name.into(), superclass.map(From::from), methods);

        Self::ClassDeclaraion(Box::new(declaration))
    }

    pub fn block(statements: Vec<ChumskySpanned<Statement>>) -> Self {
        let statements = statements.into_iter().map(From::from).collect::<Vec<_>>();
        Self::Block(statements)
    }

    pub fn if_branch(
        condition: ChumskySpanned<Expr>,
        then_: ChumskySpanned<Self>,
        else_: Option<ChumskySpanned<Self>>,
    ) -> Self {
        Self::If {
            condition: condition.into(),
            then_: Box::new(then_.into()),
            else_: else_.map(|e| Box::new(e.into())),
        }
    }

    pub fn while_loop(condition: ChumskySpanned<Expr>, body: ChumskySpanned<Self>) -> Self {
        Self::While {
            condition: condition.into(),
            body: Box::new(body.into()),
        }
    }

    pub fn for_loop(
        init: ChumskySpanned<Self>,
        condition: Option<ChumskySpanned<Expr>>,
        increment: Option<ChumskySpanned<Expr>>,
        statement: ChumskySpanned<Self>,
    ) -> Self {
        Self::For(Box::new(ForLoopStmt::new(
            init.into(),
            condition.map(From::from),
            increment.map(From::from),
            statement.into(),
        )))
    }
}

/// Parses an expression statement, e.g. `1 + 2;`
///
/// Grammar rule: `exprStmt → expression ";" ;`
pub fn expression_stmt<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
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
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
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
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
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
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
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
        let mut class_decl = Recursive::declare();

        // TODO: re-evaluate, the declarations and `statement` rule seem a little off, clean up.
        stmt.define({
            let block = expr
                .clone()
                .repeated()
                .collect::<Vec<_>>()
                .delimited_by(just(Token::LeftBrace), just(Token::RightBrace))
                .map_with(|statements, e| Statement::block(statements).with_span(e.span()))
                .labelled("block");

            // A list of parameters
            let parameters = ident()
                .separated_by(just(Token::Comma))
                .collect::<Vec<_>>()
                .labelled("parameters");

            // A function / method body
            let body = expr
                .clone()
                .repeated()
                .collect::<Vec<_>>()
                .delimited_by(just(Token::LeftBrace), just(Token::RightBrace))
                .labelled("body");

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
                    .then(just(Token::ElseKw).ignore_then(statement.clone()).or_not())
                    .map_with(|((expr, then_stmt), else_stmt), e| {
                        Statement::if_branch(expr, then_stmt, else_stmt).with_span(e.span())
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
                just(Token::FunKw)
                    .ignore_then(ident())
                    .then(
                        parameters
                            .clone()
                            .delimited_by(just(Token::LeftParen), just(Token::RightParen)),
                    )
                    .then(body.clone())
                    .map_with(|((ident, parameters), body), e| {
                        Statement::fun_decl(ident, parameters, body).with_span(e.span())
                    })
            });

            // class declaration
            class_decl.define({
                let method_decl = ident()
                    .then(
                        parameters
                            .clone()
                            .delimited_by(just(Token::LeftParen), just(Token::RightParen)),
                    )
                    .then(body.clone())
                    .map(|((name, parameters), body)| {
                        let parameters = parameters.into_iter().map(From::from).collect::<Vec<_>>();
                        let body = body.into_iter().map(From::from).collect::<Vec<_>>();
                        Function::new(name.into(), parameters, body)
                    })
                    .spanned()
                    .labelled("method");

                just(Token::ClassKw)
                    .ignore_then(ident())
                    .then(
                        just(Token::Less)
                            .ignore_then(ident())
                            .labelled("superclass")
                            .or_not(),
                    )
                    .then(
                        method_decl
                            .repeated()
                            .collect::<Vec<_>>()
                            .delimited_by(just(Token::LeftBrace), just(Token::RightBrace)),
                    )
                    .map_with(|((name, superclass), methods), e| {
                        Statement::class_decl(name, superclass, methods).with_span(e.span())
                    })
                    .labelled("class")
            });

            // declaration rule
            class_decl.or(var_declaration()).or(fun_decl).or(statement)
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

    #[test]
    fn parses_empty_class() {
        let source = r#"
            class Empty {}
        "#;
        assert!(parse_stmt(source).is_ok());
    }

    #[test]
    fn parses_class_with_single_method() {
        let source = r#"
            class Single {
                hello(n) {
                    print n;
                }
            }
        "#;
        assert!(parse_stmt(source).is_ok());
    }

    #[test]
    fn parses_class_declaration_with_methods() {
        let source = r#"
            class Breakfast {
                cook() {
                    print "Eggs a-fryin'!";
                }

                serve(who) {
                    print "Enjoy your breakfast, " + who + ".";
                }
            }
        "#;
        assert!(parse_stmt(source).is_ok());
    }

    #[test]
    fn parses_class_with_superclass() {
        let source = r#"
            class Foo < Bar {}
        "#;
        assert!(parse_stmt(source).is_ok());
    }
}
