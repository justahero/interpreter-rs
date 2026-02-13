mod binary;
mod declaration;
mod expr;
mod group;
mod literal;
mod parser;
mod statement;
mod unary;

use std::ops::Range;

use chumsky::{error::Rich, span::Spanned};
use ci_scanner::Token;

pub use binary::{BinaryExpr, BinaryOp};
pub use expr::{Expr, Variable};
pub use group::GroupExpr;
pub use literal::Literal;
pub use parser::LoxParser;
pub use statement::Statement;
pub use unary::{UnaryExpr, UnaryOp};

pub type Span = chumsky::span::SimpleSpan;

pub type ExprResult<'tokens> = Result<Spanned<Expr>, Vec<Rich<'tokens, Token>>>;
pub type StmtResult<'tokens> = Result<Spanned<Statement>, Vec<Rich<'tokens, Token>>>;

/// Generic parser error built from underlying [`chumsky::error::Rich`] object.
#[derive(Debug, Clone, PartialEq)]
pub struct ParserError {
    reason: String,
    start: usize,
    end: usize,
}

impl ParserError {
    /// Converts the error into a [`std::ops::Range`]
    pub fn into_range(self) -> Range<usize> {
        self.start..self.end
    }

    /// Returns the error reason.
    pub fn reason(&self) -> &str {
        self.reason.as_str()
    }

    /// Returns the span
    pub fn span(&self) -> Range<usize> {
        self.start..self.end
    }
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

impl From<&Rich<'_, Token>> for ParserError {
    fn from(rich: &Rich<'_, Token>) -> Self {
        Self {
            reason: rich.reason().to_string(),
            start: rich.span().start,
            end: rich.span().end,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use chumsky::{
        input::{BoxedStream, MappedInput},
        span::SimpleSpan,
    };
    use ci_scanner::{Scanner, Token};

    /// Helper function to return Result
    pub fn scan_tokens(
        input: &str,
    ) -> MappedInput<'_, Token, SimpleSpan, BoxedStream<'_, (Token, SimpleSpan)>> {
        Scanner::new(input).scan_tokens()
    }
}
