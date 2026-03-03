use crate::{Expr, Spanned};

#[derive(Debug, Clone, PartialEq)]
pub struct GroupExpr {
    pub expr: Spanned<Expr>,
}

impl std::fmt::Display for GroupExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({})", self.expr)
    }
}

impl GroupExpr {
    pub fn new(expr: Spanned<Expr>) -> Self {
        Self { expr }
    }
}
