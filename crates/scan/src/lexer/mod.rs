mod token;
mod token_kind;

pub use token::Token;
pub use token_kind::TokenKind;

#[derive(Debug)]
pub struct Lexer<'a> {
    inner: logos::Lexer<'a, TokenKind>,
}
