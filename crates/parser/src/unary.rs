use chumsky::{
    error::Rich,
    input::ValueInput,
    prelude::*,
    span::{SimpleSpan, SpanWrap},
};
use ci_scanner::Token;

use crate::{Expr, Literal};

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

pub fn negate<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Expr, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    recursive(|p| {
        let number = {
            let parenthesized = p
                .clone()
                .delimited_by(just(Token::LeftParen), just(Token::RightParen))
                .spanned()
                .map(Expr::group)
                .labelled("Parentheses");

            let number = select! {
                Token::Number(value) => Expr::number(value),
                Token::Ident(ident) => Expr::ident(ident),
            }
            .labelled("Number");

            parenthesized.or(number)
        };

        one_of(Token::Minus)
            .repeated()
            .foldr_with(number, |token, expr, e| {
                let spanned = expr.with_span(e.span());
                Expr::unary(token, spanned)
            })
            .labelled("-")
    })
}

pub fn bang<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Expr, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    recursive(|p| {
        let primary = {
            let parenthesized = p
                .clone()
                .delimited_by(just(Token::LeftParen), just(Token::RightParen))
                .spanned()
                .map(Expr::group)
                .labelled("Parentheses");

            let primary = select! {
                Token::NilKw => Expr::Literal(Literal::Nil),
                Token::TrueKw => Expr::Literal(Literal::True),
                Token::FalseKw => Expr::Literal(Literal::False),
                Token::String(string) => Expr::Literal(Literal::String(string)),
                Token::Number(value) => Expr::number(value),
                Token::Ident(ident) => Expr::ident(ident),
            }
            .labelled("Primary");

            parenthesized.or(primary)
        };

        one_of(Token::Bang)
            .repeated()
            .foldr_with(primary, |token, expr, e| {
                let spanned = expr.with_span(e.span());
                Expr::unary(token, spanned)
            })
            .labelled("!")
    })
}

/// Parses all unary expressions, e.g. `-1`, `!hello`, `!!(true)`
pub fn unary_expr<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Expr, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    recursive(|_p| bang().or(negate()))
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
    }

    #[test]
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
        assert!(parse_unary("!!!variable").is_ok());
    }
}
