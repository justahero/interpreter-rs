use chumsky::{
    Parser,
    error::Rich,
    extra,
    input::{Input, Stream, ValueInput},
    select,
    span::SimpleSpan,
};
use interpreter_scanner::{Scanner, Token};

use crate::Expr;

/// Implements the parser combinator.
pub fn parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Expr, extra::Err<Rich<'tokens, Token>>>
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    select! {
        Token::Plus => Expr::Dummy,
    }
}

#[derive(Debug)]
pub struct LoxParser<'a> {
    scanner: Scanner<'a>,
}

impl<'a> LoxParser<'a> {
    pub fn new(scanner: Scanner<'a>) -> Self {
        Self { scanner }
    }

    /// Expose source
    pub fn source(&self) -> &'a str {
        self.scanner.source()
    }

    /// Parse the incoming tokens
    pub fn parse(self) -> Result<Expr, Vec<Rich<'a, Token>>> {
        let Self { scanner } = self;
        let length = scanner.source().len();
        let tokens = scanner.scan();
        let token_stream = Stream::from_iter(tokens).map((0..length).into(), |(t, s)| (t, s));
        parser().parse(token_stream).into_result()
    }
}

#[cfg(test)]
mod tests {
    use crate::LoxParser;
    use interpreter_scanner::Scanner;

    #[test]
    fn test_parser() {
        let scanner: Scanner<'_> = Scanner::new("var language = \"lox\"");
        let _result = LoxParser::new(scanner).parse();
        // TODO: implement parser to support above lox source.
        // assert!(result.is_ok());
    }
}
