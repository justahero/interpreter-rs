use crate::TokenKind;

/// Represents a single token in the token tree.
#[derive(Debug)]
pub struct Token {
    /// The parsed token.
    pub token_kind: TokenKind,
    /// The lexeme that is parsed
    pub lexeme: String,
    /// The line this token appears
    pub line: usize,
    /// The start offset of the token in the line.
    pub offset_start: u32,
    /// The end offset of the token in the line.
    pub offset_end: u32,
}

impl Token {
    
}
