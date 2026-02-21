use chumsky::{
    IterParser, Parser,
    error::Rich,
    extra,
    input::ValueInput,
    prelude::*,
    span::{SimpleSpan, Spanned},
};
use ci_scanner::Token;

use crate::{Expr, literal::primary};

const MAX_NUMBER_OF_ARGUMENTS: usize = 255;

/// Parses a function call of the form `foo(1, 2)`.
///
/// When arguments are given, at least one expression is expected.
pub fn function_call<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    recursive(|p| {
        let arguments = just(Token::LeftParen)
            .ignore_then(
                p.clone()
                    .separated_by(just(Token::Comma))
                    .at_most(MAX_NUMBER_OF_ARGUMENTS)
                    .collect::<Vec<_>>()
                    .labelled("function args"),
            )
            .then_ignore(just(Token::RightParen));

        primary()
            .then(arguments.or_not())
            .map_with(|(expr, arguments), e| Expr::call(expr, arguments).with_span(e.span()))
            .labelled("function call")
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnCallExpr {
    /// The function callee, the name.
    pub callee: Spanned<Expr>,
    /// The list of optional arguments passed to the function.
    pub arguments: Vec<Spanned<Expr>>,
}

impl FnCallExpr {
    pub fn new(callee: Spanned<Expr>, arguments: Vec<Spanned<Expr>>) -> Self {
        Self { callee, arguments }
    }
}

impl std::fmt::Display for FnCallExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let args = self
            .arguments
            .iter()
            .map(|arg| arg.inner.to_string())
            .collect::<Vec<_>>()
            .join(",");
        write!(f, "{}({})", self.callee.inner, args)
    }
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{ExprResult, call::function_call, tests::scan_tokens};

    /// Helper function to parse unary calls.
    fn parse_call(input: &str) -> ExprResult<'_> {
        function_call().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parses_calls() {
        assert!(parse_call("test(1, 2)").is_ok());
        assert!(parse_call("test(true)").is_ok());
        assert!(parse_call("test()").is_ok());
        assert!(parse_call("foo(bar(1), 2)").is_ok());
    }

    #[test]
    fn returns_error_with_invalid_callee_types() {
        assert!(parse_call(r#""unknown".(1, 2)"#).is_err());
    }

    #[test]
    fn returns_error_with_invalid_args() {
        assert!(parse_call("test(var a = 2);").is_err());
        assert!(parse_call("test(b = 2);").is_err());
    }
}
