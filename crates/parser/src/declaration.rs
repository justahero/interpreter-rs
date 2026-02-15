use chumsky::{Parser, error::Rich, input::ValueInput, prelude::*};
use ci_scanner::Token;

use crate::{Statement, Variable, parser::expr_parser};

/// Parses a variable declaration, e.g. `var name = "Lisa";`.
///
/// Grammar rule: `varDecl → "var" IDENTIFIER ( "=" expression )? ";"`
pub fn var_declaration<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    let ident = any()
        .filter(Token::is_ident)
        .map_with(|t, e| Variable::Ident(t.to_string()).with_span(e.span()));

    just(Token::VarKw)
        .ignore_then(ident)
        .then(just(Token::Equal).ignore_then(expr_parser()).or_not())
        .then_ignore(just(Token::Semicolon))
        .map_with(|(variable, expr), e| {
            Statement::VarDeclaration(variable, expr).with_span(e.span())
        })
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{StmtResult, declaration::var_declaration, tests::scan_tokens};

    /// Helper to parse a variable declaration from input.
    fn parse_decl(input: &str) -> StmtResult<'_> {
        var_declaration().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parses_variables() {
        assert!(parse_decl("var language;").is_ok());
        assert!(parse_decl("var language = \"lox\";").is_ok());
    }
}
