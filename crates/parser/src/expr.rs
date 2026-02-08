#[derive(Debug)]
pub enum BinaryOp {
    BangEqual,
    EqualEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Slash,
    Star,
    Minus,
    Plus,
}

#[derive(Debug)]
pub struct BinaryExpr {
    pub left: Expr,
    pub operator: BinaryOp,
    pub right: Expr,
}

#[derive(Debug)]
pub enum Expr {
    /// A dummy expression
    Dummy,
    /// A binary expression, e.g.
    Binary(Box<BinaryExpr>),
}
