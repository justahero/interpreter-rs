use chumsky::{
    error::Rich,
    input::ValueInput,
    prelude::*,
    span::{SimpleSpan, SpanWrap},
};
use ci_scanner::Token;

use crate::{Expr, literal::primary};

/// Represents all supported unaryy operations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnaryOp {
    /// Flips the boolean value, e.g. `!foo`
    Bang,
    /// Negates the expression, e.g. `-bar`
    Negate,
}

impl UnaryOp {
    pub fn cast(token: Token) -> Option<Self> {
        match token {
            Token::Bang => Some(UnaryOp::Bang),
            Token::Minus => Some(UnaryOp::Negate),
            _ => None,
        }
    }
}

impl std::fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnaryOp::Bang => write!(f, "!"),
            UnaryOp::Negate => write!(f, "-"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnaryExpr {
    pub op: UnaryOp,
    pub right: Spanned<Expr>,
}

impl UnaryExpr {
    pub fn new(op: UnaryOp, right: Spanned<Expr>) -> Self {
        Self { op, right }
    }
}

impl std::fmt::Display for UnaryExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.op, self.right.inner)
    }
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

const MAX_NUMBER_OF_ARGUMENTS: usize = 255;

/// Parses all unary expressions, e.g. `-1`, `!hello`, `!!(true)` and function calls
pub fn unary_expr<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    let mut negate = Recursive::declare();
    let mut bang = Recursive::declare();
    let mut call = Recursive::declare();

    recursive(|p| {
        let parenthesized = p
            .clone()
            .delimited_by(just(Token::LeftParen), just(Token::RightParen))
            .map(Expr::group)
            .labelled("parentheses")
            .spanned();

        negate.define({
            just(Token::Minus)
                .to(UnaryOp::Negate)
                .repeated()
                .foldr_with(parenthesized.clone().or(call.clone()), |op, expr, e| {
                    Expr::unary(op, expr).with_span(e.span())
                })
        });

        bang.define({
            just(Token::Bang)
                .to(UnaryOp::Bang)
                .repeated()
                .foldr_with(parenthesized.clone().or(call.clone()), |token, expr, e| {
                    Expr::unary(token, expr).with_span(e.span())
                })
                .labelled("!")
        });

        call.define({
            let arguments = p
                .clone()
                .separated_by(just(Token::Comma))
                .at_most(MAX_NUMBER_OF_ARGUMENTS)
                .collect::<Vec<_>>()
                .labelled("function args");

            let ident = select! {
                Token::Ident(ident) => Expr::ident(ident),
            }
            .spanned()
            .labelled("ident");

            let call = ident
                .then(
                    arguments
                        .or_not()
                        .delimited_by(just(Token::LeftParen), just(Token::RightParen)),
                )
                .map_with(|(callee, arguments), e| {
                    Expr::call(callee, arguments).with_span(e.span())
                })
                .labelled("function call");

            call.or(primary())
        });

        call.or(negate).or(bang)
    })
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{ExprResult, tests::scan_tokens, unary::unary_expr};

    /// Helper function to parse unary expression.
    fn parse_unary(input: &str) -> ExprResult<'_> {
        unary_expr().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parses_unary_negate_expressions() {
        assert!(parse_unary("-32").is_ok());
        assert!(parse_unary("--32").is_ok());
        assert!(parse_unary("---(32)").is_ok());
        assert!(parse_unary("-((32))").is_ok());
        assert!(parse_unary("-abc").is_ok());
        assert!(parse_unary("-(-test(1, 2))").is_ok());
    }

    #[test]
    #[ignore]
    fn detects_invalid_negate_expressions() {
        assert!(parse_unary("-true").is_err());
        assert!(parse_unary("-(-false)").is_err());
        assert!(parse_unary("-\"hello\"").is_err());
    }

    #[test]
    fn parses_unary_bang_expressions() {
        assert!(parse_unary("!true").is_ok());
        assert!(parse_unary("!!false").is_ok());
        assert!(parse_unary("!0.0").is_ok());
        assert!(parse_unary("!\"hello\"").is_ok());
        assert!(parse_unary("!(!!variable)").is_ok());
        assert!(parse_unary("!isvalid(1, 2)").is_ok());
    }

    #[test]
    fn parses_function_calls() {
        assert!(parse_unary("hello()").is_ok());
        assert!(parse_unary("test(-1)").is_ok());
        assert!(parse_unary("hello(-bar(!1))").is_ok());
        assert!(parse_unary("hello(wolrd(1, 2), true)").is_ok());
    }
}
