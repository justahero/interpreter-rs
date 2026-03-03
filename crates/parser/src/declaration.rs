use chumsky::{
    Parser, error::Rich, input::ValueInput, prelude::*, span::Spanned as ChumskySpanned,
};
use ci_scanner::Token;

use crate::{Statement, literal::ident, parser::expression};

/// Parses a variable declaration, e.g. `var name = "Lisa";`.
///
/// Grammar rule: `varDecl → "var" IDENTIFIER ( "=" expression )? ";"`
pub fn var_declaration<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    just(Token::VarKw)
        .ignore_then(ident())
        .then(just(Token::Equal).ignore_then(expression()).or_not())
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
    fn parse_var_decl(input: &str) -> StmtResult<'_> {
        var_declaration().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parses_variables() {
        assert!(parse_var_decl("var language;").is_ok());
        assert!(parse_var_decl("var language = \"lox\";").is_ok());
    }
}
