use crate::{Literal, binary::BinaryExpr, group::GroupExpr};

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// A literal, e.g. `nil`, `1234`
    Literal(Literal),
    /// A binary expression, e.g. `1 + 2`
    Binary(Box<BinaryExpr>),
    /// Grouped expression, delimited by parentheses
    Group(Box<GroupExpr>),
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Literal(literal) => write!(f, "{literal}"),
            Expr::Binary(expr) => write!(f, "{}", expr.as_ref()),
            Expr::Group(inner) => write!(f, "{}", inner),
        }
    }
}

impl Expr {
    pub fn group(expr: Expr) -> Self {
        Self::Group(Box::new(GroupExpr::new(expr)))
    }
}
