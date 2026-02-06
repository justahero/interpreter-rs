mod token;
mod token_kind;

pub use token::Token;
pub(crate) use token_kind::{Extra, TokenKind};

#[derive(Debug)]
pub struct Lexer<'a> {
    inner: logos::Lexer<'a, TokenKind>,
}
