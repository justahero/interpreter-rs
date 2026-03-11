use crate::{
    MAX_NUMBER_OF_ARGUMENTS, ParserError, Property, Spanned, expr::GetExpr, literal::primary,
};
use chumsky::{
    Parser, error::Rich, input::ValueInput, prelude::*, span::Spanned as ChumskySpanned,
};
use ci_scanner::Token;

use crate::{Expr, Variable, binary::equality, literal::ident};

#[derive(Debug, Clone, PartialEq)]
pub struct AssignmentExpr {
    /// The variable handle / identifier
    pub variable: Spanned<Variable>,
    /// The assignment expression.
    pub right: Spanned<Expr>,
}

impl AssignmentExpr {
    pub fn new(variable: Spanned<Variable>, right: Spanned<Expr>) -> Self {
        Self { variable, right }
    }
}

impl std::fmt::Display for AssignmentExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} = {}", self.variable, self.right)
    }
}

/// Assignment expression parser, e. g. `foo = true;`
///
/// Grammar rule: `expression = assignment`
pub fn assignment<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    let mut call = Recursive::declare();

    recursive(|p| {
        call.define({
            let arguments = p
                .clone()
                .separated_by(just(Token::Comma))
                .at_most(MAX_NUMBER_OF_ARGUMENTS)
                .collect::<Vec<_>>()
                .labelled("function args");

            let method = ident()
                .then(
                    arguments
                        .clone()
                        .or_not()
                        .delimited_by(just(Token::LeftParen), just(Token::RightParen)),
                )
                .map(|(callee, arguments)| Property::Call(callee, arguments))
                .spanned()
                .labelled("method");

            let ident = ident().map(Property::Ident).spanned().labelled("property");

            let call = primary()
                .then(
                    arguments
                        .or_not()
                        .delimited_by(just(Token::LeftParen), just(Token::RightParen)),
                )
                .map_with(|(callee, arguments), e| {
                    Expr::call(callee, arguments).with_span(e.span())
                })
                .labelled("function call");

            call.or(primary()).foldl_with(
                just(Token::Dot).ignore_then(method.or(ident)).repeated(),
                |expr, next: ChumskySpanned<Property>, e| match next.inner {
                    Property::Ident(ident) => Expr::get(expr, ident).with_span(e.span()),
                    Property::Call(callee, arguments) => {
                        let get = Expr::get(expr, callee).with_span(e.span());
                        Expr::call(get, arguments).with_span(e.span())
                    }
                },
            )
        });

        let assignment = call
            .then(just(Token::Equal).ignore_then(equality()))
            .map(|(left, right)| match left.inner {
                Expr::Variable { variable } => Expr::Assignment(Box::new(AssignmentExpr {
                    variable,
                    right: right.into(),
                })),
                Expr::Get(get) => {
                    let GetExpr { name, expr } = *get;
                    Expr::Set {
                        expr: Box::new(expr),
                        name,
                        value: Box::new(right.into()),
                    }
                }
                _ => Expr::Error(ParserError::new(
                    format!("Cannot assign to '{}'", left.inner),
                    left.span.start,
                    left.span.end,
                )),
            })
            .spanned();

        assignment.or(equality())
    })
}

#[cfg(test)]
mod tests {
    use chumsky::{Parser, span::Spanned as ChumskySpanned};

    use crate::{Expr, ExprResult, ParserError, assignment::assignment, tests::scan_tokens};

    /// Helper function to run assignment parser
    fn parse(input: &str) -> ExprResult<'_> {
        assignment().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parses_assignments() {
        assert!(parse("language = false").is_ok());
        assert!(parse("foo = 1 >= 2").is_ok());
        assert!(parse("foo = 3 * 4").is_ok());
        assert!(parse("foo = 8 - 4").is_ok());
        assert!(parse("foo = (8 + (1 * 3))").is_ok());
        assert!(parse("foo = !1").is_ok());
    }

    #[test]
    fn parses_assignments_with_setters() {
        assert!(parse("someObject.someProperty = value").is_ok());
        assert!(parse("breakfast.omelette.filling.meat = ham").is_ok());
        assert!(parse("hello(1).world = true").is_ok());
    }

    #[test]
    fn assignment_fails_with_invalid_expressions() {
        assert!(parse("!1 = 2").is_err());
        assert!(parse("1 or 2 = 3").is_err());
        assert!(matches!(
            parse("false = true"),
            Ok(ChumskySpanned {
                inner: Expr::Error(ParserError { .. }),
                ..
            })
        ));
    }
}
