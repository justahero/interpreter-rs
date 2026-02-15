use chumsky::{input::ValueInput, prelude::*};
use ci_scanner::Token;

use crate::{Statement, declaration::declaration_parser};

/// Parses a block statement, e.g. `{ ... }`
pub fn block_parser<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Statement>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    recursive(|p| {
        // TODO: define block, add recovery strategy.
        let block = p
            .clone()
            .delimited_by(just(Token::LeftBrace), just(Token::RightBrace));

        block
            .labelled("block")
            .foldl_with(declaration_parser().repeated(), |a, _, e| {
                Statement::Block(vec![a]).with_span(e.span())
            })
    })
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{StmtResult, block::block_parser, tests::scan_tokens};

    /// Helper to parse a block statement.
    fn parse_block(input: &str) -> StmtResult<'_> {
        block_parser().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn parses_blocks() {
        assert!(parse_block("{ print 1; }").is_ok());
        assert!(parse_block("{ {} }").is_ok());
        assert!(parse_block("{ var language = true; ").is_err());
    }
}
