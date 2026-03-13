use chumsky::{
    Parser,
    error::Rich,
    extra,
    input::ValueInput,
    prelude::*,
    select,
    span::{SimpleSpan, Spanned as ChumskySpanned},
};
use ci_scanner::Token;

use crate::{Expr, Variable};

/// Represents a literal, that cannot be further reduced.
///
/// See https://craftinginterpreters.com/parsing-expressions.html#ambiguity-and-the-parsing-game
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    /// The `nil` value.
    Nil,
    /// A number represented as [`f64`], e.g. `1234` or `43.21`
    Number(f64),
    /// A quoted String
    String(String),
    /// The true value
    True,
    /// The false value
    False,
}

impl Literal {
    pub fn cast(token: Token) -> Option<Self> {
        match token {
            Token::NilKw => Some(Self::Nil),
            Token::TrueKw => Some(Self::True),
            Token::FalseKw => Some(Self::False),
            Token::Number(value) => Some(Self::Number(value)),
            Token::String(string) => Some(Self::String(string)),
            _ => None,
        }
    }
}

impl std::fmt::Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Literal::Nil => write!(f, "nil"),
            Literal::Number(value) => write!(f, "{value}"),
            Literal::String(string) => write!(f, "\"{string}\""),
            Literal::True => write!(f, "true"),
            Literal::False => write!(f, "false"),
        }
    }
}

/// Parses all literals.
///
/// Grammar rule: `NUMBER | STRING | "true" | "false" | "nil" ;`
pub fn literal<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    select! {
        Token::NilKw => Expr::Literal(Literal::Nil),
        Token::Number(number) => Expr::Literal(Literal::Number(number)),
        Token::String(string) => Expr::Literal(Literal::String(string)),
        Token::TrueKw => Expr::Literal(Literal::True),
        Token::FalseKw => Expr::Literal(Literal::False),
    }
    .spanned()
    .labelled("literal")
}

/// Parses an identifier as variable if found.
pub fn ident<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Variable>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    select! {
        Token::Ident(ident) => Variable::new(ident)
    }
    .spanned()
    .labelled("ident")
}

/// Parses primary expression following this rule:
///
/// primary → NUMBER | STRING | "true" | "false" | "nil" | "(" expression ")" | IDENTIFIER;
pub fn primary<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    recursive(|p| {
        let parentheses = p
            .clone()
            .delimited_by(just(Token::LeftParen), just(Token::RightParen))
            .map(Expr::group)
            .spanned();

        let this = just(Token::ThisKw)
            .spanned()
            .map(Expr::this)
            .spanned()
            .labelled("this");

        let primary = literal().or(ident().map(Expr::ident).spanned()).or(this);

        primary.or(parentheses)
    })
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{Expr, ExprResult, Literal, literal::primary, tests::scan_tokens};

    /// Test helper to parser primary expressions.
    fn parse_primary(input: &str) -> ExprResult<'_> {
        primary().parse(scan_tokens(input)).into_result()
    }

    #[track_caller]
    fn assert_parse_literal(input: &str, literal: Literal) {
        let result = parse_primary(input);
        assert!(result.is_ok());
        let expr = result.expect("Failed to get expr");
        assert_eq!(expr.inner, Expr::Literal(literal));
    }

    #[test]
    fn parses_literals() {
        assert_parse_literal("true", Literal::True);
        assert_parse_literal("false", Literal::False);
        assert_parse_literal("nil", Literal::Nil);
        assert_parse_literal("1.23", Literal::Number(1.23));
        assert_parse_literal("\"hello\"", Literal::String("hello".to_string()));
    }

    #[test]
    fn parse_idents() {
        assert!(parse_primary("test").is_ok());
        assert!(parse_primary("(test)").is_ok());
    }

    #[test]
    fn parses_primary_expressions() {
        assert!(parse_primary("(12)").is_ok());
        assert!(parse_primary("((42))").is_ok());
        assert!(parse_primary("variable").is_ok());
    }
}
