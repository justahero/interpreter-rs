mod assignment;
mod binary;
mod declaration;
mod expr;
mod group;
mod literal;
mod parser;
mod statement;

use std::{
    ops::Range,
    sync::atomic::{AtomicUsize, Ordering},
};

use chumsky::error::Rich;
use ci_scanner::Token;

pub use assignment::AssignmentExpr;
pub use binary::{BinaryExpr, BinaryOp, FnCallExpr, LogicalExpr, LogicalOp, UnaryExpr, UnaryOp};
pub use expr::{Expr, Variable};
pub use group::GroupExpr;
pub use literal::Literal;
pub use parser::LoxParser;
pub use statement::{ForLoopStmt, Function, Statement};

pub type Span = chumsky::span::SimpleSpan;

pub type ExprResult<'tokens> = Result<chumsky::span::Spanned<Expr>, Vec<Rich<'tokens, Token>>>;
pub type StmtResult<'tokens> = Result<chumsky::span::Spanned<Statement>, Vec<Rich<'tokens, Token>>>;

/// Type to represent some value with a span.
#[derive(Debug, Clone, PartialEq)]
pub struct Spanned<T> {
    /// The inner value
    pub value: T,
    /// The span the value covers in the source.
    pub span: std::ops::Range<usize>,
    /// An internal generated id to identify nodes later.
    id: usize,
}

impl<T> Spanned<T> {
    pub fn new(value: T, span: std::ops::Range<usize>) -> Self {
        Self {
            value,
            span,
            id: Self::generate_id(),
        }
    }

    /// Generates an internal unique id.
    fn generate_id() -> usize {
        static COUNTER: AtomicUsize = AtomicUsize::new(1);
        COUNTER.fetch_add(1, Ordering::Relaxed)
    }

    /// Returns the internal id
    pub fn id(&self) -> usize {
        self.id
    }
}

impl<T> std::ops::Deref for Spanned<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> From<chumsky::span::Spanned<T>> for Spanned<T> {
    fn from(spanned: chumsky::span::Spanned<T>) -> Self {
        Self::new(spanned.inner, spanned.span.into_range())
    }
}

impl<T: ToString> std::fmt::Display for Spanned<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value.to_string())
    }
}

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
