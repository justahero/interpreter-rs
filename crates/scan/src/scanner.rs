use logos::Logos;

use crate::{Token, lexer::TokenKind};

#[derive(Debug)]
pub struct ScanError {
    pub message: String,
    pub span_start: usize,
    pub span_end: usize,
    pub line: usize,
}

impl ScanError {
    pub fn new(message: String, span_start: usize, span_end: usize, line: usize) -> Self {
        Self {
            message,
            span_start,
            span_end,
            line,
        }
    }
}

/// Interface around `logos::Lexer` to scan & tokenize input.
pub struct Scanner<'a> {
    lexer: logos::Lexer<'a, TokenKind>,
}

impl<'a> Scanner<'a> {
    /// Receives the input.
    pub fn new(input: &'a str) -> Self {
        Self {
            lexer: TokenKind::lexer(input),
        }
    }

    /// Returns the list of parsed tokens or returns an error.
    pub fn scan(self) -> Result<Vec<Token>, ScanError> {
        let mut tokens = Vec::new();
        let source = self.lexer.source().to_string();
        let mut line = 1;

        for (token_result, span) in self.lexer.spanned() {
            let span_start = span.start;
            let span_end = span.end;

            match token_result {
                Ok(token_kind) => {
                    if token_kind == TokenKind::NewLine {
                        line += 1;
                    }
                    let token_kind = token_kind.to_string();
                    let lexeme = source[span_start..span_end].to_string();
                    let token = Token::new(token_kind, lexeme, span_start, span_end, line);
                    tokens.push(token);
                }
                Err(error) => {
                    return Err(ScanError::new(
                        error.to_string(),
                        span_start,
                        span_end,
                        line,
                    ));
                }
            }
        }

        Ok(tokens)
    }
}

#[cfg(test)]
mod tests {
    use crate::Scanner;

    #[test]
    fn scans_source() {
        let source = "var language = \"lox\";\nprint \"hello world\";";
        let scanner = Scanner::new(source);
        let result = scanner.scan();

        assert!(result.is_ok());
    }
}
