use chumsky::{
    Parser,
    error::Rich,
    extra,
    input::ValueInput,
    prelude::*,
    span::{SimpleSpan, Spanned as ChumskySpanned},
};
use ci_scanner::{Scanner, Token};

use crate::{
    Expr, ParserError,
    assignment::assignment,
    statement::{Statement, statement},
};

/// Implements the top level expression parser.
///
/// Top level Lox grammar rule:
/// assignment → IDENTIFIER "=" assignment
///            | equality ;
///
pub fn expression<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    assignment()
}

/// Implements the program parser, parses statements
pub fn program_parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Vec<ChumskySpanned<Statement>>, extra::Err<Rich<'tokens, Token>>>
+ Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    statement().repeated().collect::<Vec<_>>()
}

#[derive(Debug)]
pub struct LoxParser<'a> {
    scanner: Scanner<'a>,
}

impl<'a> LoxParser<'a> {
    pub fn new(scanner: Scanner<'a>) -> Self {
        Self { scanner }
    }

    /// Creates a [`LoxParser`] from input, avoiding to expose the [`Scanner`].
    pub fn scan(input: &'a str) -> Self {
        LoxParser::new(Scanner::new(input))
    }

    /// Expose source
    pub fn source(&self) -> &'a str {
        self.scanner.source()
    }

    /// Parses an expression from tokens
    pub fn parse(self) -> Result<crate::Spanned<Expr>, Vec<ParserError>> {
        expression()
            .parse(self.scanner.scan_tokens())
            .into_result()
            .map(crate::Spanned::from)
            .map_err(|errors| errors.iter().map(|error| error.into()).collect::<Vec<_>>())
    }

    /// Parse a full program / statements.
    pub fn parse_program(self) -> Result<Vec<crate::Spanned<Statement>>, Vec<ParserError>> {
        program_parser()
            .parse(self.scanner.scan_tokens())
            .into_result()
            .map(|statements| statements.into_iter().map(Into::into).collect::<Vec<_>>())
            .map_err(|errors| errors.iter().map(|error| error.into()).collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use crate::{LoxParser, ParserError, Spanned, Statement};

    /// Helper function to parse source input.
    ///
    /// Statements need to end with semicolon.
    fn parse(input: &str) -> Result<Vec<Spanned<Statement>>, Vec<ParserError>> {
        LoxParser::scan(input).parse_program()
    }

    #[test]
    fn parse_var_declaration() {
        assert!(parse("var language = \"lox\";").is_ok())
    }

    #[test]
    fn parse_statement() {
        assert!(parse("print true;").is_ok());
    }

    #[test]
    fn parses_statement_with_for_loop() {
        let source = r#"
            var a = 0;
            var temp;
            for (var b = 1; a < 10000; b = temp + b) {
                print a;
                temp = a;
                a = b;
            }"#;
        assert!(parse(source).is_ok());
    }

    #[test]
    fn parses_statement_with_comments() {
        let source = r#"
            // this is a comment
            var language = "lox"; // <-- variable defintion
            print language;       // print it
        "#;
        assert!(parse(source).is_ok());
    }

    #[test]
    fn parses_assignment_of_class_method_to_variable() {
        let source = r#"
            var m = object.method;
            m(argument);
        "#;
        assert!(parse(source).is_ok());
    }

    #[test]
    fn parses_insertion_of_function_to_new_instance_field() {
        let source = r#"
            class Box {}

            fun notMethod(argument) {
                print "called function with " + argument;
            }

            var box = Box();
            box.function = notMethod;
            box.function("argument");
        "#;
        assert!(parse(source).is_ok());
    }
}
