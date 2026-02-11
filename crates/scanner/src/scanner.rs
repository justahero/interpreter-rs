use chumsky::{
    input::{BoxedStream, Input, MappedInput, Stream},
    span::SimpleSpan,
};
use logos::Logos;

pub use crate::Token;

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
#[derive(Debug)]
pub struct Scanner<'a> {
    lexer: logos::Lexer<'a, Token>,
}

impl<'a> Scanner<'a> {
    /// Receives the input.
    pub fn new(input: &'a str) -> Self {
        Self {
            lexer: Token::lexer(input),
        }
    }

    /// Expose source input.
    pub fn source(&self) -> &'a str {
        self.lexer.source()
    }

    /// Returns the list of parsed tokens or returns an error.
    pub fn scan(self) -> impl Iterator<Item = (Token, SimpleSpan)> {
        self.lexer.spanned().map(|(result, span)| match result {
            Ok(token) => (token, SimpleSpan::from(span)),
            Err(error) => (
                Token::SyntaxError(error.to_string()),
                SimpleSpan::from(span),
            ),
        })
    }

    /// Alternative method to create a token stream.
    pub fn scan_tokens(
        self,
    ) -> MappedInput<'a, Token, SimpleSpan, BoxedStream<'a, (Token, SimpleSpan)>> {
        let input_length = self.source().len();
        let tokens_iter = self.scan();
        Stream::from_iter(tokens_iter)
            .boxed()
            .map((0..input_length).into(), move |(t, s)| (t, s))
    }
}

#[cfg(test)]
mod tests {
    use crate::Scanner;

    #[test]
    fn scans_source() {
        let source = "var language = \"lox\";\nprint \"hello world\";";
        let scanner = Scanner::new(source);
        let errors = scanner
            .scan()
            .filter(|(token, _)| token.is_error())
            .collect::<Vec<_>>();
        dbg!(&errors);
        assert!(errors.is_empty());
    }

    #[test]
    fn scans_unknown_char() {
        let source = "var language: hello;";
        let errors = Scanner::new(source)
            .scan()
            .filter(|(token, _)| !token.is_error())
            .collect::<Vec<_>>();
        assert!(!errors.is_empty());
    }
}
