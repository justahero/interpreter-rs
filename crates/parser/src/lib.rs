mod binary;
mod expr;
mod group;
mod literal;
mod parser;
mod unary;

pub use binary::{BinaryExpr, BinaryOp};
use chumsky::error::Rich;
pub use expr::Expr;
use interpreter_scanner::Token;
pub use literal::Literal;
pub use parser::LoxParser;
pub use unary::{UnaryExpr, UnaryOp};

pub type ParseResult<'tokens> = Result<Expr, Rich<'tokens, Token>>;

#[derive(Debug, thiserror::Error, Clone, PartialEq)]
pub enum ParserError {
    #[error("Missing right paren")]
    MissingRightParen,
    #[error("Unknown error")]
    Unknown,
}

#[cfg(test)]
pub(crate) mod tests {
    use chumsky::{
        input::{BoxedStream, MappedInput},
        span::SimpleSpan,
    };
    use interpreter_scanner::{Scanner, Token};

    /// Helper function to return Result
    pub fn scan_tokens(
        input: &str,
    ) -> MappedInput<'_, Token, SimpleSpan, BoxedStream<'_, (Token, SimpleSpan)>> {
        Scanner::new(input).scan_tokens()
    }
}
