#![allow(dead_code)]

use chumsky::{Parser, error::Rich, extra, input::ValueInput, prelude::*, span::SimpleSpan};
use ci_scanner::Token;

use crate::{Expr, unary::unary_expr};

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum BinaryOp {
    BangEqual,
    EqualEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Div,
    Mul,
    Subtract,
    Add,
}

impl BinaryOp {
    pub fn cast(token: Token) -> Option<Self> {
        match token {
            Token::BangEqual => Some(BinaryOp::BangEqual),
            Token::EqualEqual => Some(BinaryOp::EqualEqual),
            Token::Less => Some(BinaryOp::Less),
            Token::LessEqual => Some(BinaryOp::LessEqual),
            Token::Greater => Some(BinaryOp::Greater),
            Token::GreaterEqual => Some(BinaryOp::GreaterEqual),
            Token::Slash => Some(BinaryOp::Div),
            Token::Star => Some(BinaryOp::Mul),
            Token::Minus => Some(BinaryOp::Subtract),
            Token::Plus => Some(BinaryOp::Add),
            _ => None,
        }
    }
}

impl std::fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinaryOp::BangEqual => write!(f, "!="),
            BinaryOp::EqualEqual => write!(f, "=="),
            BinaryOp::Less => write!(f, "<"),
            BinaryOp::LessEqual => write!(f, "<="),
            BinaryOp::Greater => write!(f, ">"),
            BinaryOp::GreaterEqual => write!(f, ">="),
            BinaryOp::Div => write!(f, "/"),
            BinaryOp::Mul => write!(f, "*"),
            BinaryOp::Subtract => write!(f, "-"),
            BinaryOp::Add => write!(f, "+"),
        }
    }
}

/// Combines all possible binary expression parsers with precedence.
pub(crate) fn binary_expr<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Expr, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    recursive(|p| {
        let parenthesized = p
            .clone()
            .delimited_by(just(Token::LeftParen), just(Token::RightParen))
            .spanned()
            .map(Expr::group);

        let unary = parenthesized.or(unary_expr());

        // TODO: fix spans
        let op = just(Token::Star)
            .to(BinaryOp::Mul)
            .or(just(Token::Slash).to(BinaryOp::Div));
        let factor = unary
            .clone()
            .foldl_with(op.then(unary).repeated(), |lhs, (op, rhs), e| {
                let lhs = lhs.with_span(e.span());
                let rhs = rhs.with_span(e.span());
                Expr::binary(lhs, op, rhs)
            })
            .labelled("factor");

        let op = just(Token::Plus)
            .to(BinaryOp::Add)
            .or(just(Token::Minus).to(BinaryOp::Subtract));
        let term = factor
            .clone()
            .foldl_with(op.then(factor).repeated(), |lhs, (op, rhs), e| {
                let lhs = lhs.with_span(e.span());
                let rhs = rhs.with_span(e.span());
                Expr::binary(lhs, op, rhs)
            })
            .labelled("term");

        let op = just(Token::BangEqual)
            .to(BinaryOp::BangEqual)
            .or(just(Token::EqualEqual).to(BinaryOp::EqualEqual));
        let equality = term
            .clone()
            .foldl_with(op.then(term).repeated(), |lhs, (op, rhs), e| {
                let lhs = lhs.with_span(e.span());
                let rhs = rhs.with_span(e.span());
                Expr::binary(lhs, op, rhs)
            })
            .labelled("equality");

        // handle comparison operators
        let op = just(Token::Greater)
            .to(BinaryOp::Greater)
            .or(just(Token::GreaterEqual).to(BinaryOp::GreaterEqual))
            .or(just(Token::Less).to(BinaryOp::Less))
            .or(just(Token::LessEqual).to(BinaryOp::LessEqual));
        equality
            .clone()
            .foldl_with(op.then(equality).repeated(), |lhs, (op, rhs), e| {
                let lhs = lhs.with_span(e.span());
                let rhs = rhs.with_span(e.span());
                Expr::binary(lhs, op, rhs)
            })
            .labelled("comparison")
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct BinaryExpr {
    pub left: Spanned<Expr>,
    pub op: BinaryOp,
    pub right: Spanned<Expr>,
}

impl BinaryExpr {
    pub fn new(left: Spanned<Expr>, op: BinaryOp, right: Spanned<Expr>) -> Self {
        Self { left, op, right }
    }
}

impl std::fmt::Display for BinaryExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {} {})", self.left.inner, self.op, self.right.inner)
    }
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use super::binary_expr;
    use crate::{Expr, ExprResult, tests::scan_tokens};

    fn parse_binary(input: &str) -> ExprResult<'_> {
        binary_expr().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parse_binary_calculations() {
        assert!(matches!(parse_binary("1 * 2"), Ok(Expr::Binary(_))));
        assert!(matches!(parse_binary("4 / 0"), Ok(Expr::Binary(_))));
        assert!(matches!(parse_binary("4 + 10"), Ok(Expr::Binary(_))));
        assert!(matches!(parse_binary("123 - 23"), Ok(Expr::Binary(_))));
    }

    #[test]
    fn parse_nested_binary() {
        assert!(parse_binary("(1 * (3 - 1)) == 1").is_ok());
    }

    #[test]
    fn parse_invalid_binary_calculations() {
        assert!(parse_binary("12 * * 2").is_err());
        assert!(parse_binary("(1 * (3 - 4) == 1").is_err());
        assert!(parse_binary("((1 * 13) - 4 * (1 : 2))").is_err());
    }

    #[test]
    fn parse_binary_comparisons() {
        assert!(matches!(parse_binary("1 != 2"), Ok(Expr::Binary(_))));
        assert!(matches!(parse_binary("42 == 42"), Ok(Expr::Binary(_))));
        assert!(matches!(parse_binary("1 == 4"), Ok(Expr::Binary(_))));
        assert!(matches!(parse_binary("1 < 4"), Ok(Expr::Binary(_))));
        assert!(matches!(parse_binary("1 <= 4"), Ok(Expr::Binary(_))));
        assert!(matches!(parse_binary("5 > 4"), Ok(Expr::Binary(_))));
        assert!(matches!(parse_binary("9 >= 4"), Ok(Expr::Binary(_))));
    }

    #[test]
    fn parse_invalid_binary_comparisons() {
        assert!(parse_binary("a ! b").is_err());
        assert!(parse_binary("a == == b").is_err());
        assert!(parse_binary("a <> b").is_err());
    }
}
