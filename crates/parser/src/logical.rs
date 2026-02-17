use chumsky::{
    error::Rich,
    extra,
    input::ValueInput,
    prelude::*,
    span::{SimpleSpan, Spanned},
};
use ci_scanner::Token;

use crate::{Expr, binary::equality};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LogicalOp {
    /// Marks logical and operator.
    And,
    /// Marks logical or operator.
    Or,
}

impl std::fmt::Display for LogicalOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogicalOp::And => write!(f, "and"),
            LogicalOp::Or => write!(f, "or"),
        }
    }
}

pub fn logical<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    let op = just(Token::AndKw)
        .to(LogicalOp::And)
        .or(just(Token::OrKw).to(LogicalOp::Or));
    equality()
        .clone()
        .foldl_with(op.then(equality()).repeated(), |lhs, (op, rhs), e| {
            Expr::logical(lhs, op, rhs).with_span(e.span())
        })
        .labelled("logical")
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogicalExpr {
    pub lhs: Spanned<Expr>,
    pub op: LogicalOp,
    pub rhs: Spanned<Expr>,
}

impl LogicalExpr {
    pub fn new(lhs: Spanned<Expr>, op: LogicalOp, rhs: Spanned<Expr>) -> Self {
        Self { lhs, op, rhs }
    }
}

impl std::fmt::Display for LogicalExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} {}", self.lhs.inner, self.op, self.rhs.inner)
    }
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{ExprResult, logical::logical, tests::scan_tokens};

    /// Helper function to parse a logical operation
    fn parse_logical(input: &str) -> ExprResult<'_> {
        logical().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parses_logical_operators() {
        assert!(parse_logical("true and false").is_ok());
        assert!(parse_logical("(1 + 2) or (3 * 4)").is_ok());
    }
}
