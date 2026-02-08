/// Represents a single token in the token tree.
#[derive(Debug)]
pub struct Token {
    /// String representation of the token kind
    pub token_kind: String,
    /// The lexeme that is parsed
    pub lexeme: String,
    /// The start offset of the token in the line.
    pub span_start: usize,
    /// The end offset of the token in the line.
    pub span_end: usize,
    /// The line in which this error occurred.
    pub line: usize,
}

impl Token {
    pub(crate) fn new(
        token_kind: String,
        lexeme: String,
        span_start: usize,
        span_end: usize,
        line: usize,
    ) -> Self {
        Self {
            token_kind,
            lexeme,
            span_start,
            span_end,
            line,
        }
    }
}
