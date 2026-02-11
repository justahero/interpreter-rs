#![allow(dead_code)]

use chumsky::{Parser, error::Rich, extra, input::ValueInput, prelude::*, span::SimpleSpan};
use ci_scanner::Token;

use crate::{Expr, unary::unary_expr};

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    BangEqual,
    EqualEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Slash,
    Star,
    Minus,
    Plus,
}

// TODO: replace with TryFrom and handle the Err in parser.
impl BinaryOp {
    pub fn cast(token: Token) -> Option<Self> {
        match token {
            Token::BangEqual => Some(BinaryOp::BangEqual),
            Token::EqualEqual => Some(BinaryOp::EqualEqual),
            Token::Less => Some(BinaryOp::Less),
            Token::LessEqual => Some(BinaryOp::LessEqual),
            Token::Greater => Some(BinaryOp::Greater),
            Token::GreaterEqual => Some(BinaryOp::GreaterEqual),
            Token::Slash => Some(BinaryOp::Slash),
            Token::Star => Some(BinaryOp::Star),
            Token::Minus => Some(BinaryOp::Minus),
            Token::Plus => Some(BinaryOp::Plus),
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
            BinaryOp::Slash => write!(f, "/"),
            BinaryOp::Star => write!(f, "*"),
            BinaryOp::Minus => write!(f, "-"),
            BinaryOp::Plus => write!(f, "+"),
        }
    }
}

pub(crate) fn binary_expr<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Expr, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    recursive(|p| {
        let parenthesized = p
            .clone()
            .delimited_by(just(Token::LeftParen), just(Token::RightParen))
            .map(Expr::group);

        let unary = parenthesized.or(unary_expr());

        let factor = unary
            .clone()
            .foldl(
                one_of([Token::Star, Token::Slash]).then(unary).repeated(),
                |lhs, (op, rhs)| Expr::logic(lhs, op, rhs),
            )
            .labelled("factor");

        let term = factor
            .clone()
            .foldl(
                one_of([Token::Plus, Token::Minus]).then(factor).repeated(),
                |lhs, (op, rhs)| Expr::logic(lhs, op, rhs),
            )
            .labelled("term");

        let euqality = term
            .clone()
            .foldl(
                any().filter(Token::is_equality).then(term).repeated(),
                |lhs, (op, rhs)| Expr::logic(lhs, op, rhs),
            )
            .labelled("equality");

        // handle comparison operators
        euqality
            .clone()
            .foldl(
                any().filter(Token::is_comparison).then(euqality).repeated(),
                |lhs, (op, rhs)| Expr::logic(lhs, op, rhs),
            )
            .labelled("comparison")
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct BinaryExpr {
    pub left: Expr,
    pub op: BinaryOp,
    pub right: Expr,
}

impl BinaryExpr {
    pub fn new(left: Expr, op: BinaryOp, right: Expr) -> Self {
        Self { left, op, right }
    }
}

impl std::fmt::Display for BinaryExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {} {})", self.left, self.op, self.right)
    }
}

#[cfg(test)]
mod tests {
    use chumsky::{Parser, error::Rich};
    use ci_scanner::Token;

    use super::binary_expr;
    use crate::{Expr, tests::scan_tokens};

    fn parse_binary(input: &str) -> Result<Expr, Vec<Rich<'_, Token>>> {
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
