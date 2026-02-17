use chumsky::{Parser, error::Rich, input::ValueInput, prelude::*};
use ci_scanner::Token;

use crate::{Expr, Variable, binary::equality, logical::logical};

#[derive(Debug, Clone, PartialEq)]
pub struct AssignmentExpr {
    /// The variable handle / identifier
    pub variable: Spanned<Variable>,
    /// The assignment expression.
    pub rhs: Spanned<Expr>,
}

impl AssignmentExpr {
    pub fn new(variable: Spanned<Variable>, rhs: Spanned<Expr>) -> Self {
        Self { variable, rhs }
    }
}

impl std::fmt::Display for AssignmentExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} = {}", self.variable.inner, self.rhs.inner)
    }
}

/// Parses an IDENTIFIER.
pub fn ident<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Variable>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    any()
        .filter(Token::is_ident)
        .map_with(|t, e| Variable::Ident(t.to_string()).with_span(e.span()))
}

/// Assignment expression parser, e. g. `foo = true;`
///
/// Grammar rule: `expression = assignment`
pub fn assignment_expr<'tokens, I>()
-> impl chumsky::Parser<'tokens, I, Spanned<Expr>, extra::Err<Rich<'tokens, Token>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    let assignment = ident()
        .then(just(Token::Equal).ignore_then(equality()))
        .then_ignore(just(Token::Semicolon))
        .map_with(|(variable, expr), e| Expr::assignment(variable, expr).with_span(e.span()));

    assignment.or(logical())
}

#[cfg(test)]
mod tests {
    use chumsky::Parser;

    use crate::{ExprResult, assignment::assignment_expr, tests::scan_tokens};

    /// Helper function to run assignment parser
    fn parse_assignment(input: &str) -> ExprResult<'_> {
        assignment_expr().parse(scan_tokens(input)).into_result()
    }

    #[test]
    fn assignments() {
        assert!(parse_assignment("language = false;").is_ok());
        assert!(parse_assignment("foo = 1 >= 2;").is_ok());
        assert!(parse_assignment("foo = 3 * 4;").is_ok());
        assert!(parse_assignment("foo = 8 - 4;").is_ok());
        assert!(parse_assignment("foo = (8 + (1 * 3));").is_ok());
        assert!(parse_assignment("foo = !1;").is_ok());
    }
}
