use logos::Logos;
use thiserror::Error;

use crate::{Token, TokenKind};

#[derive(Debug, Error)]
pub enum ScanError {
    #[error("Unknown token found: {0}")]
    UnknownToken(String),
}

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

        for (token, span) in self.lexer.spanned() {
            match token {
                Ok(token) => todo!(""),
                Err(_) => todo!(),
            }
        }

        Ok(tokens)
    }
}

impl<'a> Iterator for Scanner<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(token_kind) = self.lexer.next() {
        }

        todo!()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn scans_source() {}
}
