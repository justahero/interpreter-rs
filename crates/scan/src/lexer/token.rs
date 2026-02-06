use crate::lexer::TokenKind;

/// Represents a single token in the token tree.
#[derive(Debug)]
pub struct Token {
    /// The parsed token.
    pub token_kind: TokenKind,
    /// The lexeme that is parsed
    pub lexeme: String,
    /// The start offset of the token in the line.
    pub span_start: usize,
    /// The end offset of the token in the line.
    pub span_end: usize,
}
impl Token {
    pub(crate) fn new(
        token_kind: TokenKind,
        lexeme: String,
        span_start: usize,
        span_end: usize,
    ) -> Self {
        Self {
            token_kind,
            lexeme,
            span_start,
            span_end,
        }
    }
}
