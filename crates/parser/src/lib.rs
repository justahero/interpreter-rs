mod binary;
mod expr;
mod group;
mod literal;
mod parser;

pub use expr::Expr;
pub use literal::Literal;
pub use parser::LoxParser;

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
