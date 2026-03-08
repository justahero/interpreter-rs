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
        .map_with(|(variable, expr), e| Statement::var_decl(variable, expr).with_span(e.span()))
}

/// Parses a class declaration.
///
/// Grammar rule: `classDecl → "class" IDENTIFIER "{" function* "}" ;`
pub fn class_declaration<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, ChumskySpanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    let parameters = ident()
        .separated_by(just(Token::Comma))
        .collect::<Vec<_>>()
        .labelled("parameters");
    let method_decl = ident().then(parameters.clone());

    just(Token::ClassKw)
        .ignore_then(ident())
        .then(
            method_decl
                .repeated()
                .collect::<Vec<_>>()
                .delimited_by(just(Token::LeftBrace), just(Token::RightBrace)),
        )
        .map_with(|(name, _methods), e| Statement::class_decl(name).with_span(e.span()))
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{
        StmtResult,
        declaration::{class_declaration, var_declaration},
        tests::scan_tokens,
    };

    /// Helper to parse a class declaration from input.
    fn parse_class_decl(input: &str) -> StmtResult<'_> {
        class_declaration().parse(scan_tokens(input)).into_result()
    }

    /// Helper to parse a variable declaration from input.
    fn parse_var_decl(input: &str) -> StmtResult<'_> {
        var_declaration().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parses_variables() {
        assert!(parse_var_decl("var language;").is_ok());
        assert!(parse_var_decl("var language = \"lox\";").is_ok());
    }

    #[test]
    fn parses_empty_class() {
        let source = r#"
            class Empty {}
        "#;
        assert!(parse_class_decl(source).is_ok());
    }

    #[test]
    fn parses_class_declaration_with_methods() {
        let source = r#"
            class Breakfast {
                cook() {
                    print "Eggs a-fryin'!";
                }

                serve(who) {
                    print "Enjoy your breakfast, " + who + ".";
                }
            }
        "#;
        assert!(parse_class_decl(source).is_ok());
    }
}
