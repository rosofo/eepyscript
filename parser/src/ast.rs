#[derive(Debug, Clone)]
pub struct Program(pub Vec<Node>);

#[derive(Debug, Clone)]
pub enum Node {
    Expr(Expr),
    Statement(Statement),
}

#[derive(Debug, Clone)]
pub enum Expr {
    I32(i32),
    Ident(String),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    Func(Func),
}
#[derive(Debug, Clone)]
pub struct Func(pub Vec<Param>, pub Scope);

#[derive(Debug, Clone)]
pub enum Statement {
    Assignment(Assignment),
    Return(Expr),
}

#[derive(Debug, Clone)]
pub struct Assignment {
    pub name: String,
    pub expr: Expr,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Scope {
    pub statements: Vec<Statement>,
}
